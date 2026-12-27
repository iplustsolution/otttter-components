use crate::Strs;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipWay {
    pub name: String,
    pub code: String,
    pub prompt: Option<String>,
}

impl<A: ToString, B: ToString> From<(A, B)> for SnipWay {
    fn from((name, code): (A, B)) -> SnipWay {
        SnipWay { name: name.to_string(), code: code.to_string(), prompt: None }
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for SnipWay {
    fn from((name, code, prompt): (A, B, C)) -> SnipWay {
        SnipWay { name: name.to_string(), code: code.to_string(), prompt: Some(prompt.to_string()) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipWays(pub Vec<SnipWay>);

impl<W: Into<SnipWay>> From<Vec<W>> for SnipWays {
    fn from(all: Vec<W>) -> SnipWays {
        SnipWays(all.into_iter().map(Into::into).collect())
    }
}

impl<W: Into<SnipWay>, const N: usize> From<[W; N]> for SnipWays {
    fn from(all: [W; N]) -> SnipWays {
        SnipWays(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipStep {
    pub title: String,
    pub code: String,
    pub note: Option<String>,
}

impl From<&str> for SnipStep {
    fn from(code: &str) -> SnipStep {
        SnipStep { code: code.into(), ..SnipStep::default() }
    }
}

impl From<String> for SnipStep {
    fn from(code: String) -> SnipStep {
        SnipStep { code, ..SnipStep::default() }
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for SnipStep {
    fn from((title, code): (A, B)) -> SnipStep {
        SnipStep { title: title.to_string(), code: code.to_string(), note: None }
    }
}

impl<A: ToString, B: ToString, C: ToString> From<(A, B, C)> for SnipStep {
    fn from((title, code, note): (A, B, C)) -> SnipStep {
        SnipStep { title: title.to_string(), code: code.to_string(), note: Some(note.to_string()) }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipSteps(pub Vec<SnipStep>);

impl<S: Into<SnipStep>> From<Vec<S>> for SnipSteps {
    fn from(all: Vec<S>) -> SnipSteps {
        SnipSteps(all.into_iter().map(Into::into).collect())
    }
}

impl<S: Into<SnipStep>, const N: usize> From<[S; N]> for SnipSteps {
    fn from(all: [S; N]) -> SnipSteps {
        SnipSteps(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipBlank {
    pub name: String,
    pub label: Option<String>,
    pub value: String,
    pub hint: Option<String>,
    pub choices: Vec<String>,
    pub secret: bool,
    pub optional: bool,
    pub encoded: bool,
    pub number: bool,
}

pub fn fillin(name: impl ToString) -> SnipBlank {
    SnipBlank { name: name.to_string(), ..SnipBlank::default() }
}

impl SnipBlank {
    pub fn value(mut self, value: impl ToString) -> Self {
        self.value = value.to_string();
        self
    }

    pub fn label(mut self, label: impl ToString) -> Self {
        self.label = Some(label.to_string());
        self
    }

    pub fn hint(mut self, hint: impl ToString) -> Self {
        self.hint = Some(hint.to_string());
        self
    }

    pub fn choices(mut self, choices: impl Into<Strs>) -> Self {
        self.choices = choices.into().0;
        if self.value.is_empty() && !self.optional {
            self.value = self.choices.first().cloned().unwrap_or_default();
        }
        self
    }

    pub fn secret(mut self) -> Self {
        self.secret = true;
        self
    }

    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }

    pub fn encoded(mut self) -> Self {
        self.encoded = true;
        self
    }

    pub fn number(mut self) -> Self {
        self.number = true;
        self
    }

    pub fn title(&self) -> String {
        self.label.clone().unwrap_or_else(|| self.name.replace(['_', '-'], " "))
    }
}

impl From<&str> for SnipBlank {
    fn from(name: &str) -> SnipBlank {
        fillin(name)
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for SnipBlank {
    fn from((name, value): (A, B)) -> SnipBlank {
        fillin(name).value(value)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipBlanks(pub Vec<SnipBlank>);

impl<B: Into<SnipBlank>> From<Vec<B>> for SnipBlanks {
    fn from(all: Vec<B>) -> SnipBlanks {
        SnipBlanks(all.into_iter().map(Into::into).collect())
    }
}

impl<B: Into<SnipBlank>, const N: usize> From<[B; N]> for SnipBlanks {
    fn from(all: [B; N]) -> SnipBlanks {
        SnipBlanks(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipFlag {
    pub text: String,
    pub tip: String,
    pub on: bool,
}

pub fn cliflag(text: impl ToString, tip: impl ToString) -> SnipFlag {
    SnipFlag { text: text.to_string(), tip: tip.to_string(), on: false }
}

impl SnipFlag {
    pub fn on(mut self) -> Self {
        self.on = true;
        self
    }
}

impl From<&str> for SnipFlag {
    fn from(text: &str) -> SnipFlag {
        cliflag(text, "")
    }
}

impl<A: ToString, B: ToString> From<(A, B)> for SnipFlag {
    fn from((text, tip): (A, B)) -> SnipFlag {
        cliflag(text, tip)
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnipFlags(pub Vec<SnipFlag>);

impl<F: Into<SnipFlag>> From<Vec<F>> for SnipFlags {
    fn from(all: Vec<F>) -> SnipFlags {
        SnipFlags(all.into_iter().map(Into::into).collect())
    }
}

impl<F: Into<SnipFlag>, const N: usize> From<[F; N]> for SnipFlags {
    fn from(all: [F; N]) -> SnipFlags {
        SnipFlags(all.into_iter().map(Into::into).collect())
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WebCall {
    pub url: String,
    pub method: Option<String>,
    pub headers: Vec<(String, String)>,
    pub query: Vec<(String, String)>,
    pub body: Option<String>,
}

pub fn webcall(url: impl ToString) -> WebCall {
    WebCall { url: url.to_string(), ..WebCall::default() }
}

impl From<&str> for WebCall {
    fn from(url: &str) -> WebCall {
        webcall(url)
    }
}

impl From<String> for WebCall {
    fn from(url: String) -> WebCall {
        webcall(url)
    }
}

pub(super) fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_' | b'.' | b'~') {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

fn held(text: &str) -> bool {
    text.starts_with('{') && text.ends_with('}') && !text.contains([' ', '"', ':'])
}

fn posix(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

fn power(text: &str) -> String {
    format!("'{}'", text.replace('\'', "''"))
}

impl WebCall {
    pub fn method(mut self, method: impl ToString) -> Self {
        self.method = Some(method.to_string().trim().to_ascii_uppercase());
        self
    }

    pub fn header(mut self, name: impl ToString, value: impl ToString) -> Self {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }

    pub fn bearer(self, token: impl ToString) -> Self {
        self.header("Authorization", format!("Bearer {}", token.to_string()))
    }

    pub fn query(mut self, name: impl ToString, value: impl ToString) -> Self {
        self.query.push((name.to_string(), value.to_string()));
        self
    }

    pub fn body(mut self, body: impl ToString) -> Self {
        self.body = Some(body.to_string());
        self
    }

    pub fn json(self, body: impl ToString) -> Self {
        self.header("Content-Type", "application/json").body(body)
    }

    pub fn verb(&self) -> String {
        self.method.clone().unwrap_or_else(|| if self.body.is_some() { "POST".into() } else { "GET".into() })
    }

    pub fn full(&self) -> String {
        let mut url = self.url.clone();
        for (name, value) in &self.query {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&encode(name));
            url.push('=');
            url.push_str(&if held(value) { value.clone() } else { encode(value) });
        }
        url
    }

    pub(super) fn ways(&self) -> SnipWays {
        let (verb, url) = (self.verb(), self.full());
        let usual = if self.body.is_some() { "POST" } else { "GET" };
        let named = verb != usual;
        let mut curl = vec![if named { format!("curl -X {} {}", super::quote::word(&verb, super::quote::Tongue::Posix), posix(&url)) } else { format!("curl {}", posix(&url)) }];
        let mut wget = vec![if named || self.body.is_some() { format!("wget -qO- --method={} {}", super::quote::word(&verb, super::quote::Tongue::Posix), posix(&url)) } else { format!("wget -qO- {}", posix(&url)) }];
        let mut shell = vec![format!("Invoke-RestMethod {}", power(&url))];
        if verb != "GET" {
            shell.push(format!("-Method {}", super::quote::word(&verb, super::quote::Tongue::Power)));
        }
        for (name, value) in &self.headers {
            curl.push(format!("-H {}", posix(&format!("{name}: {value}"))));
            wget.push(format!("--header={}", posix(&format!("{name}: {value}"))));
        }
        if !self.headers.is_empty() {
            let all: Vec<String> = self.headers.iter().map(|(name, value)| format!("{} = {}", power(name), power(value))).collect();
            shell.push(format!("-Headers @{{ {} }}", all.join("; ")));
        }
        if let Some(body) = &self.body {
            curl.push(format!("--data-raw {}", posix(body)));
            wget.push(format!("--body-data={}", posix(body)));
            shell.push(format!("-Body {}", power(body)));
        }
        SnipWays(vec![
            SnipWay::from(("curl", curl.join(" \\\n  "))),
            SnipWay::from(("wget", wget.join(" \\\n  "))),
            SnipWay::from(("PowerShell", shell.join(" `\n  "), "PS>")),
        ])
    }
}
