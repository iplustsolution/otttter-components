const VOID: [&str; 5] = ["submit", "button", "reset", "image", "hidden"];
const PRIVATE: [&str; 5] = ["cc-", "password", "one-time-code", "card", "cvc"];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub label: String,
    pub choice: String,
    pub value: String,
    pub on: bool,
    pub must: bool,
    pub live: bool,
    pub secret: bool,
    pub quiet: bool,
}

impl Found {
    pub fn ticks(&self) -> bool {
        matches!(self.kind.as_str(), "checkbox" | "radio")
    }

    pub fn text(&self) -> String {
        match self.kind.as_str() {
            "checkbox" => if self.on { "Yes".into() } else { "No".into() },
            "radio" if !self.choice.is_empty() => self.choice.clone(),
            _ if self.secret && !self.value.is_empty() => "\u{2022}".repeat(8),
            _ => self.value.trim().to_string(),
        }
    }

    pub fn pick(&self) -> Option<String> {
        let quoted = |text: &str| text.replace('\\', "\\\\").replace('"', "\\\"").replace(['<', '\n'], "");
        if self.kind == "radio" && !self.name.is_empty() {
            return Some(format!("[name=\"{}\"]", quoted(&self.name)));
        }
        if !self.id.is_empty() {
            return Some(format!("[id=\"{}\"]", quoted(&self.id)));
        }
        (!self.name.is_empty()).then(|| format!("[name=\"{}\"]", quoted(&self.name)))
    }

    pub fn key(&self) -> &str {
        [&self.name, &self.label, &self.id].into_iter().find(|text| !text.is_empty()).map_or("", String::as_str)
    }

    fn call(&mut self, text: &str, asked: &str) {
        if self.kind == "radio" && !asked.is_empty() {
            self.choice = text.into();
            self.label = asked.into();
        } else {
            self.label = text.into();
        }
    }

    fn full(&self) -> bool {
        self.on || !self.value.trim().is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Open {
    Label { to: String, text: String, from: usize },
    Title(String),
    Group(String),
    Legend(String),
    Button(usize, String),
    Quiet,
    Plain,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sight {
    pub title: String,
    pub optional: bool,
    pub found: Vec<Found>,
    open: Vec<Open>,
    labels: Vec<(String, String, String)>,
    asked: String,
    begun: bool,
}

impl Sight {
    fn quiet(&self) -> bool {
        self.open.contains(&Open::Quiet)
    }

    pub fn open(&mut self, tag: &str, attr: &dyn Fn(&str) -> Option<String>) {
        if !self.begun {
            self.begun = true;
            self.optional = attr("data-optional").is_some();
        }
        let is = |name: &str, value: &str| attr(name).as_deref() == Some(value);
        let quiet = self.quiet() || is("aria-hidden", "true") || attr("hidden").is_some() || matches!(tag, "svg" | "style" | "script" | "option");
        let known = |found: &mut Found| {
            found.id = attr("id").unwrap_or_default();
            found.name = attr("name").unwrap_or_default();
            found.label = attr("aria-label").or_else(|| attr("placeholder")).unwrap_or_default();
            found.value = attr("value").unwrap_or_default();
            found.on = attr("checked").is_some();
            found.live = attr("required").is_some() && attr("disabled").is_none();
            found.must = found.live || is("aria-required", "true");
            let kept = attr("autocomplete").unwrap_or_default();
            found.secret = found.kind == "password" || PRIVATE.iter().any(|word| kept.contains(word) || found.name.contains(word));
            found.quiet = quiet;
        };
        let kind = attr("type").unwrap_or_else(|| "text".into());
        let next = match tag {
            "input" if VOID.contains(&kind.as_str()) => Open::Plain,
            "input" | "textarea" | "select" => {
                let mut found = Found { kind: if tag == "input" { kind } else { tag.into() }, ..Found::default() };
                known(&mut found);
                if !quiet || found.live {
                    self.found.push(found);
                }
                if tag == "textarea" { Open::Button(self.found.len(), String::new()) } else { Open::Plain }
            }
            _ if quiet => Open::Quiet,
            "button" if attr("id").is_some() => {
                let mut found = Found { kind: "button".into(), ..Found::default() };
                known(&mut found);
                self.found.push(found);
                Open::Button(self.found.len(), String::new())
            }
            "legend" => Open::Legend(String::new()),
            _ if tag == "fieldset" || is("role", "radiogroup") => {
                let name = attr("aria-label").unwrap_or_default();
                Open::Group(std::mem::replace(&mut self.asked, name))
            }
            "label" => Open::Label { to: attr("for").unwrap_or_default(), text: String::new(), from: self.found.len() },
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" if self.title.is_empty() => Open::Title(String::new()),
            _ => Open::Plain,
        };
        self.open.push(next);
    }

    pub fn text(&mut self, more: &str) {
        if self.quiet() {
            return;
        }
        for one in &mut self.open {
            if let Open::Label { text, .. } | Open::Title(text) | Open::Legend(text) | Open::Button(_, text) = one {
                text.push_str(more);
            }
        }
    }

    pub fn close(&mut self) {
        match self.open.pop() {
            Some(Open::Title(text)) if self.title.is_empty() => self.title = text.trim().into(),
            Some(Open::Group(before)) => self.asked = before,
            Some(Open::Legend(text)) => self.asked = text.trim().trim_end_matches('*').trim().into(),
            Some(Open::Button(at, text)) => {
                if let Some(found) = at.checked_sub(1).and_then(|at| self.found.get_mut(at)).filter(|found| found.value.is_empty()) {
                    found.value = text.trim().into();
                }
            }
            Some(Open::Label { to, text, from }) => {
                let text = text.trim().trim_end_matches('*').trim().to_string();
                for found in self.found.iter_mut().skip(from) {
                    if to.is_empty() || found.id == to {
                        found.call(&text, &self.asked);
                    }
                }
                self.labels.push((to, text, self.asked.clone()));
            }
            _ => {}
        }
    }

    pub fn end(mut self) -> Sight {
        let labels = std::mem::take(&mut self.labels);
        for found in &mut self.found {
            if let Some((_, text, asked)) = labels.iter().find(|(to, text, _)| !to.is_empty() && *to == found.id && !text.is_empty()) {
                found.call(text, asked);
            }
        }
        self.found.retain(|found| found.kind != "button" || labels.iter().any(|(to, ..)| !to.is_empty() && *to == found.id));
        self
    }

    pub fn first(&self) -> Option<&Found> {
        self.found.iter().find(|found| !found.quiet && !found.id.is_empty())
    }

    pub fn seen(&self) -> impl Iterator<Item = &Found> {
        self.found.iter().filter(|found| !found.quiet)
    }

    pub fn digest(&self) -> String {
        let all: Vec<String> = self.seen().filter(|found| !found.ticks() && !found.secret).map(Found::text).filter(|text| !text.is_empty()).take(4).collect();
        all.join(" \u{b7} ")
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Typed {
    pub id: String,
    pub name: String,
    pub value: String,
    pub on: bool,
    kind: &'static str,
}

impl Typed {
    pub fn new(tag: &str, kind: &str, id: String, name: String, value: String) -> Option<Typed> {
        let kind = match (tag, kind) {
            ("input", "file") => return None,
            ("input", kind) if VOID.contains(&kind) => return None,
            ("input", "checkbox") => "checkbox",
            ("input", "radio") => "radio",
            ("input" | "textarea", _) => "text",
            ("select", _) => "select",
            _ => return None,
        };
        (!id.is_empty()).then_some(Typed { id, name, value, on: false, kind })
    }

    pub fn ticks(&self) -> bool {
        matches!(self.kind, "checkbox" | "radio")
    }

    pub fn holds(&self) -> &'static str {
        if self.ticks() { "checked" } else { "value" }
    }

    pub fn event(&self) -> &'static str {
        if self.kind == "text" { "input" } else { "change" }
    }

    fn family(&self, other: &Typed) -> bool {
        other.id == self.id || (self.kind == "radio" && !self.name.is_empty() && other.name == self.name)
    }

    pub fn told(&self, all: &[Typed]) -> Option<Typed> {
        all.iter().find(|one| self.family(one)).map(|one| Typed { on: one.on && one.id == self.id, ..one.clone() })
    }

    pub fn heard(&self, mut all: Vec<Typed>, value: String, on: bool) -> Vec<Typed> {
        all.retain(|one| !self.family(one));
        all.push(Typed { value, on, ..self.clone() });
        all
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tally {
    pub picks: Vec<String>,
    pub total: usize,
    pub empty: usize,
}

pub fn tally<'a>(all: impl IntoIterator<Item = &'a Found>) -> Tally {
    let mut out = Tally::default();
    for found in all.into_iter().filter(|found| found.must) {
        let pick = found.pick().filter(|_| found.live);
        match pick {
            Some(pick) if out.picks.contains(&pick) => continue,
            Some(pick) => out.picks.push(pick),
            None => out.empty += usize::from(!found.full()),
        }
        out.total += 1;
    }
    out
}

pub fn changed(before: &[Found], now: &[Found]) -> Vec<Found> {
    before.iter().filter(|old| now.iter().any(|new| new.id == old.id && (new.value != old.value || new.on != old.on))).cloned().collect()
}

pub(super) fn clean(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}

pub(super) fn clear(text: &str) -> String {
    let mut out = String::new();
    let mut all = text.chars();
    while let Some(c) = all.next() {
        match (c, if c == '\\' { all.next() } else { None }) {
            (_, Some('n')) => out.push('\n'),
            (_, Some('t')) => out.push('\t'),
            (_, Some(other)) => out.push(other),
            (c, None) => out.push(c),
        }
    }
    out
}

pub fn packed(all: &[Found]) -> String {
    let lines: Vec<String> = all
        .iter()
        .filter(|found| !found.secret && !found.quiet && !matches!(found.kind.as_str(), "file" | "button") && !found.key().is_empty())
        .map(|found| format!("{}\t{}\t{}", clean(found.key()), u8::from(found.on), clean(&found.value)))
        .collect();
    lines.join("\n")
}

pub fn unpacked(text: &str, now: &[Found]) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for line in text.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(key), Some(on), Some(value)) = (parts.next(), parts.next(), parts.next()) else { continue };
        let (key, on, value) = (clear(key), on == "1", clear(value));
        let free = now.iter().find(|found| found.key() == key && !found.secret && !out.iter().any(|have| have.id == found.id) && (found.kind != "radio" || found.value == value));
        if let Some(found) = free.filter(|found| found.on != on || (!found.ticks() && found.value != value)) {
            out.push(Found { on, value, ..found.clone() });
        }
    }
    out
}
