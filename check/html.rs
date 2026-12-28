const VOID: [&str; 14] = ["area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "source", "track", "wbr", "param"];
const RAW: [&str; 2] = ["script", "style"];

#[derive(Clone, Debug, Default)]
pub struct Element {
    pub tag: String,
    pub attrs: Vec<(String, String)>,
    pub parent: Option<usize>,
    pub children: Vec<Child>,
}

#[derive(Clone, Debug)]
pub enum Child {
    Element(usize),
    Text(String),
}

#[derive(Debug, Default)]
pub struct Page {
    pub elements: Vec<Element>,
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(known, _)| known == name).map(|(_, value)| value.as_str())
    }

    pub fn has(&self, name: &str) -> bool {
        self.attr(name).is_some()
    }

    pub fn role(&self) -> &str {
        self.attr("role").unwrap_or_default()
    }

    pub fn describe(&self) -> String {
        let attrs: String = self.attrs.iter().filter(|(name, _)| name != "class" && name != "style" && name != "d").map(|(name, value)| format!(" {name}={:?}", value.chars().take(60).collect::<String>())).collect();
        format!("<{}{attrs}>", self.tag)
    }
}

impl Page {
    pub fn parse(html: &str) -> Page {
        let mut page = Page { elements: vec![Element { tag: "root".into(), ..Element::default() }] };
        let mut open = vec![0usize];
        let mut rest = html;
        while !rest.is_empty() {
            let top = open[open.len() - 1];
            if let Some(comment) = rest.strip_prefix("<!--") {
                rest = comment.split_once("-->").map_or("", |(_, after)| after);
            } else if let Some(closing) = rest.strip_prefix("</") {
                let (name, after) = closing.split_once('>').expect("a closing tag ends");
                assert_eq!(page.elements[top].tag, name, "{} is closed by </{name}>", page.elements[top].describe());
                open.pop();
                rest = after;
            } else if rest.starts_with('<') {
                let (element, closed, after) = start_tag(&rest[1..]);
                let at = page.elements.len();
                let (tag, leaf) = (element.tag.clone(), closed || VOID.contains(&element.tag.as_str()));
                page.elements.push(Element { parent: Some(top), ..element });
                page.elements[top].children.push(Child::Element(at));
                rest = after;
                if RAW.contains(&tag.as_str()) {
                    let end = rest.find(&format!("</{tag}>")).expect("a script or style ends");
                    rest = &rest[end + tag.len() + 3..];
                } else if !leaf {
                    open.push(at);
                }
            } else {
                let end = rest.find('<').unwrap_or(rest.len());
                page.elements[top].children.push(Child::Text(unescape(&rest[..end])));
                rest = &rest[end..];
            }
        }
        assert_eq!(open.len(), 1, "a tag is never closed");
        page
    }

    pub fn all(&self) -> impl Iterator<Item = (usize, &Element)> {
        self.elements.iter().enumerate().skip(1)
    }

    pub fn by_id(&self, id: &str) -> Option<usize> {
        self.all().find(|(_, element)| element.attr("id") == Some(id)).map(|(at, _)| at)
    }

    pub fn above(&self, at: usize) -> impl Iterator<Item = &Element> {
        std::iter::successors(self.elements[at].parent, |at| self.elements[*at].parent).map(|at| &self.elements[at])
    }

    pub fn below(&self, at: usize) -> Vec<usize> {
        let mut found = Vec::new();
        let mut queue = vec![at];
        while let Some(next) = queue.pop() {
            for child in &self.elements[next].children {
                if let Child::Element(inner) = child {
                    found.push(*inner);
                    queue.push(*inner);
                }
            }
        }
        found
    }

    pub fn hidden(&self, at: usize) -> bool {
        let element = &self.elements[at];
        std::iter::once(element).chain(self.above(at)).any(|element| element.attr("aria-hidden") == Some("true") || element.has("hidden"))
    }

    pub fn inert(&self, at: usize) -> bool {
        std::iter::once(&self.elements[at]).chain(self.above(at)).any(|element| element.has("inert"))
    }

    pub fn text(&self, at: usize) -> String {
        let element = &self.elements[at];
        if element.attr("aria-hidden") == Some("true") {
            return String::new();
        }
        if let Some(label) = element.attr("aria-label").filter(|label| !label.trim().is_empty()) {
            return label.to_string();
        }
        if element.tag == "img" {
            return element.attr("alt").unwrap_or_default().to_string();
        }
        let parts: Vec<String> = element
            .children
            .iter()
            .map(|child| match child {
                Child::Text(text) => text.clone(),
                Child::Element(inner) => self.text(*inner),
            })
            .collect();
        parts.join(" ").trim().to_string()
    }

    pub fn name(&self, at: usize) -> String {
        let element = &self.elements[at];
        if let Some(ids) = element.attr("aria-labelledby") {
            let found: Vec<String> = ids.split_whitespace().filter_map(|id| self.by_id(id)).map(|at| self.text(at)).collect();
            if !found.join("").is_empty() {
                return found.join(" ");
            }
        }
        if let Some(label) = element.attr("aria-label").filter(|label| !label.trim().is_empty()) {
            return label.to_string();
        }
        let label = match element.tag.as_str() {
            "input" | "select" | "textarea" | "meter" | "progress" | "output" => self.label_of(at),
            "img" => element.attr("alt").unwrap_or_default().to_string(),
            _ => self.text(at),
        };
        if label.is_empty() {
            element.attr("title").unwrap_or_default().to_string()
        } else {
            label
        }
    }

    fn label_of(&self, at: usize) -> String {
        let element = &self.elements[at];
        if matches!(element.attr("type"), Some("submit" | "button" | "reset")) {
            return element.attr("value").unwrap_or_default().to_string();
        }
        let tied = element.attr("id").and_then(|id| self.all().find(|(_, label)| label.tag == "label" && label.attr("for") == Some(id)));
        let around = std::iter::successors(element.parent, |at| self.elements[*at].parent).find(|at| self.elements[*at].tag == "label");
        tied.map(|(at, _)| at).or(around).map(|at| self.text(at)).unwrap_or_default()
    }
}

fn start_tag(text: &str) -> (Element, bool, &str) {
    let end = text.find(|c: char| c.is_whitespace() || c == '>' || c == '/').expect("a tag ends");
    let mut element = Element { tag: text[..end].to_string(), ..Element::default() };
    let mut rest = text[end..].trim_start();
    loop {
        if let Some(after) = rest.strip_prefix("/>") {
            return (element, true, after);
        }
        if let Some(after) = rest.strip_prefix('>') {
            return (element, false, after);
        }
        let stop = rest.find(|c: char| c == '=' || c == '>' || c == '/' || c.is_whitespace()).expect("an attribute ends");
        assert!(stop > 0, "an attribute has no name near {}", rest.chars().take(40).collect::<String>());
        let name = rest[..stop].to_string();
        rest = &rest[stop..];
        let value = match rest.strip_prefix("=\"") {
            Some(quoted) => {
                let (value, after) = quoted.split_once('"').expect("a quoted value ends");
                rest = after;
                unescape(value)
            }
            None => String::new(),
        };
        element.attrs.push((name, value));
        rest = rest.trim_start();
    }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&#x27;", "'").replace("&amp;", "&")
}
