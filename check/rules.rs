use std::collections::BTreeSet;

use crate::html::Page;

const NAMED_ROLES: [&str; 27] = [
    "button", "link", "checkbox", "radio", "switch", "tab", "menuitem", "menuitemcheckbox", "menuitemradio", "option", "combobox", "listbox", "slider", "spinbutton", "textbox", "searchbox", "dialog", "alertdialog", "progressbar", "meter", "img",
    "region", "tabpanel", "tree", "treeitem", "radiogroup", "menu",
];
const PARENTS: [(&str, &[&str]); 8] = [
    ("option", &["listbox", "group"]),
    ("tab", &["tablist"]),
    ("menuitem", &["menu", "menubar", "group"]),
    ("menuitemcheckbox", &["menu", "menubar", "group"]),
    ("menuitemradio", &["menu", "menubar", "group"]),
    ("treeitem", &["tree", "group"]),
    ("row", &["table", "grid", "rowgroup", "treegrid"]),
    ("gridcell", &["row"]),
];
const REFERENCES: [&str; 6] = ["aria-labelledby", "aria-describedby", "aria-controls", "aria-activedescendant", "aria-errormessage", "aria-owns"];
const STATES: [&str; 11] = ["aria-expanded", "aria-selected", "aria-checked", "aria-pressed", "aria-disabled", "aria-hidden", "aria-busy", "aria-invalid", "aria-modal", "aria-required", "aria-current"];
const FLAT_ROLES: [&str; 13] = ["button", "checkbox", "img", "menuitemcheckbox", "menuitemradio", "meter", "option", "progressbar", "radio", "separator", "slider", "switch", "tab"];
const FOCUS_MARKS: [&str; 10] = ["focus-visible:outline-", "focus-visible:ring-", "focus-visible:border-", "focus:border-", "focus:ring-", "focus-within", "focus:bg-", "focus-visible:bg-", "[:focus-visible]", "focus-visible:["];
const INTERACTIVE: [&str; 6] = ["button", "input", "select", "textarea", "summary", "a"];

pub fn problems(page: &Page) -> Vec<String> {
    let mut found = Vec::new();
    names(page, &mut found);
    references(page, &mut found);
    states(page, &mut found);
    structure(page, &mut found);
    keyboard(page, &mut found);
    styles(page, &mut found);
    found.sort();
    found.dedup();
    found
}

fn names(page: &Page, found: &mut Vec<String>) {
    for (at, element) in page.all() {
        if page.hidden(at) {
            continue;
        }
        let role = element.role();
        let tag = element.tag.as_str();
        let control = matches!(tag, "button" | "select" | "textarea" | "summary" | "meter" | "progress" | "dialog" | "iframe" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "th" | "legend")
            || (tag == "a" && element.has("href"))
            || (tag == "input" && element.attr("type") != Some("hidden"));
        if (control || NAMED_ROLES.contains(&role)) && page.name(at).trim().is_empty() {
            found.push(format!("no name: {}", element.describe()));
        }
        if (role == "dialog" || role == "alertdialog" || tag == "dialog") && !element.has("aria-label") && !element.has("aria-labelledby") {
            found.push(format!("a dialog without a label: {}", element.describe()));
        }
        if tag == "img" && !element.has("alt") {
            found.push(format!("no alt: {}", element.describe()));
        }
        if tag == "svg" && role.is_empty() && !element.has("aria-label") {
            found.push(format!("an svg is neither hidden nor named: {}", element.describe()));
        }
        if matches!(tag, "div" | "span" | "p") && role.is_empty() && (element.has("aria-label") || element.has("aria-labelledby")) {
            found.push(format!("a label on an element with no role: {}", element.describe()));
        }
    }
}

fn references(page: &Page, found: &mut Vec<String>) {
    let mut ids = BTreeSet::new();
    for (_, element) in page.all() {
        if let Some(id) = element.attr("id") {
            let shared_paint = element.tag.ends_with("Gradient") && id.starts_with("oi");
            if !ids.insert(id) && !shared_paint {
                found.push(format!("the id {id:?} is used twice: {}", element.describe()));
            }
        }
    }
    for (_, element) in page.all() {
        let mut names = BTreeSet::new();
        for (name, _) in &element.attrs {
            if !names.insert(name) {
                found.push(format!("{name} is written twice: {}", element.describe()));
            }
        }
        for name in REFERENCES {
            for id in element.attr(name).unwrap_or_default().split_whitespace().filter(|id| !ids.contains(id)) {
                found.push(format!("{name} points at a missing {id:?}: {}", element.describe()));
            }
        }
        if element.tag == "label" && element.attr("for").is_some_and(|id| !ids.contains(id)) {
            found.push(format!("a label for a missing input: {}", element.describe()));
        }
    }
}

fn states(page: &Page, found: &mut Vec<String>) {
    for (at, element) in page.all() {
        for name in STATES {
            if element.attr(name).is_some_and(str::is_empty) {
                found.push(format!("{name} is empty: {}", element.describe()));
            }
        }
        let role = element.role();
        let native = element.tag == "input" || element.tag == "progress" || element.tag == "meter";
        if matches!(role, "checkbox" | "switch" | "radio" | "menuitemradio" | "menuitemcheckbox") && !native && !element.has("aria-checked") {
            found.push(format!("{role} without aria-checked: {}", element.describe()));
        }
        if matches!(role, "slider" | "meter") && !native && !element.has("aria-valuenow") {
            found.push(format!("{role} without aria-valuenow: {}", element.describe()));
        }
        if role == "tab" && !element.has("aria-selected") {
            found.push(format!("tab without aria-selected: {}", element.describe()));
        }
        if role == "combobox" && !element.has("aria-expanded") {
            found.push(format!("combobox without aria-expanded: {}", element.describe()));
        }
        if element.attr("aria-invalid") == Some("true") && !element.has("aria-describedby") && !element.has("aria-errormessage") {
            found.push(format!("invalid without a tied message: {}", element.describe()));
        }
        if let Some((_, wanted)) = PARENTS.iter().find(|(child, _)| *child == role) {
            let parent = page.above(at).find(|above| !above.role().is_empty() && !matches!(above.role(), "presentation" | "none"));
            if !parent.is_some_and(|parent| wanted.contains(&parent.role())) {
                found.push(format!("{role} outside {wanted:?}: {}", element.describe()));
            }
        }
    }
}

fn structure(page: &Page, found: &mut Vec<String>) {
    for (at, element) in page.all() {
        let parent = page.above(at).next().map(|parent| parent.tag.as_str()).unwrap_or_default();
        let allowed: &[&str] = match element.tag.as_str() {
            "li" => &["ul", "ol", "menu"],
            "dt" | "dd" => &["dl", "div"],
            "option" => &["select", "datalist", "optgroup"],
            "summary" => &["details"],
            "legend" => &["fieldset"],
            "figcaption" => &["figure"],
            _ => continue,
        };
        if !allowed.contains(&parent) {
            found.push(format!("{} inside {parent}: {}", element.tag, element.describe()));
        }
    }
    for (at, element) in page.all().filter(|(_, element)| FLAT_ROLES.contains(&element.role())) {
        for inner in page.below(at) {
            let inner = &page.elements[inner];
            let focusable = INTERACTIVE.contains(&inner.tag.as_str()) && (inner.tag != "a" || inner.has("href")) && inner.attr("type") != Some("hidden");
            if focusable {
                found.push(format!("{} is lost inside {}", inner.describe(), element.describe()));
            }
        }
    }
    for (at, element) in page.all() {
        let interactive = matches!(element.tag.as_str(), "button" | "summary") || (element.tag == "a" && element.has("href"));
        if interactive {
            for inner in page.below(at) {
                let inner = &page.elements[inner];
                if INTERACTIVE.contains(&inner.tag.as_str()) && (inner.tag != "a" || inner.has("href")) {
                    found.push(format!("{} inside {}", inner.describe(), element.describe()));
                }
            }
        }
    }
}

fn keyboard(page: &Page, found: &mut Vec<String>) {
    for (at, element) in page.all() {
        let tabindex = element.attr("tabindex").and_then(|value| value.parse::<i32>().ok());
        if tabindex.is_some_and(|value| value > 0) {
            found.push(format!("a positive tabindex: {}", element.describe()));
        }
        let native = (INTERACTIVE.contains(&element.tag.as_str()) && (element.tag != "a" || element.has("href"))) && element.attr("type") != Some("hidden");
        let reachable = (native && tabindex.is_none_or(|value| value >= 0) && !element.has("disabled")) || tabindex.is_some_and(|value| value >= 0);
        let class = element.attr("class").unwrap_or_default();
        if reachable && page.hidden(at) && !page.inert(at) && !element.has("hidden") &&!class.split_whitespace().any(|word| word == "hidden") {
            found.push(format!("focusable but hidden from screen readers: {}", element.describe()));
        }
        if matches!(element.role(), "button" | "link" | "checkbox" | "switch" | "slider" | "combobox") && !native && tabindex.is_none() {
            found.push(format!("a control the keyboard cannot reach: {}", element.describe()));
        }
    }
}

fn styles(page: &Page, found: &mut Vec<String>) {
    for (at, element) in page.all() {
        let class = element.attr("class").unwrap_or_default();
        let words: Vec<&str> = class.split_whitespace().collect();
        let moves = words.iter().any(|word| word.starts_with("animate-") && *word != "animate-none");
        let calm = |words: &[&str]| words.iter().any(|word| word.starts_with("motion-reduce:") || word.starts_with("[@media(prefers-reduced-motion"));
        if moves && !calm(&words) {
            found.push(format!("an animation that ignores reduced motion: {} {:?}", element.tag, words.iter().find(|word| word.starts_with("animate-")).unwrap_or(&"")));
        }
        let bare = words.iter().any(|word| matches!(*word, "outline-none" | "outline-hidden" | "focus:outline-none" | "focus-visible:outline-none"));
        let marked = |text: &str| FOCUS_MARKS.iter().any(|mark| text.split_whitespace().any(|word| word.contains(mark) && !word.ends_with("outline-none")));
        let typed = element.tag == "input" && matches!(element.attr("type"), Some("text" | "search"));
        let stops = !typed && (INTERACTIVE.contains(&element.tag.as_str()) || element.attr("tabindex") == Some("0"));
        let around = page.above(at).take(6).any(|above| marked(above.attr("class").unwrap_or_default()));
        if bare && stops && !marked(class) && !around {
            found.push(format!("no visible focus: {}", element.describe()));
        }
    }
}
