use otttter_components_check::cases::CASES;
use std::collections::{BTreeMap, BTreeSet};

fn rules(html: &str) -> BTreeSet<(String, String)> {
    let mut found = BTreeSet::new();
    for sheet in html.split("<style").skip(1) {
        let sheet = sheet.split_once('>').map_or("", |(_, rest)| rest).split("</style").next().unwrap_or("");
        for rule in sheet.split('}') {
            let Some((before, body)) = rule.rsplit_once('{') else { continue };
            let selector = before.rsplit(['{', ';']).next().unwrap_or("").trim();
            let plain = selector.strip_prefix(".ot-").is_some_and(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'));
            let own = selector.rsplit_once("-o").is_some_and(|(_, id)| !id.is_empty() && id.chars().all(|c| c.is_ascii_digit()));
            if plain && !own &&!before.contains("@media") && !before.contains("@supports") {
                found.insert((selector.to_string(), body.to_string()));
            }
        }
    }
    found
}

#[test]
fn no_two_components_style_the_same_class_differently() {
    let mut owners: BTreeMap<String, BTreeMap<&str, BTreeSet<String>>> = BTreeMap::new();
    for case in CASES {
        let html = otttter_reactivity::Scope::new().render(|| (case.view)().to_string());
        for (selector, body) in rules(&html) {
            owners.entry(selector).or_default().entry(case.slug).or_default().insert(body);
        }
    }
    assert!(owners.len() > 100, "only {} classes were read", owners.len());
    let mut clashes = Vec::new();
    for (selector, users) in &owners {
        let users: Vec<_> = users.iter().collect();
        for (at, (one, rules)) in users.iter().enumerate() {
            for (two, others) in &users[at + 1..] {
                if rules.is_disjoint(others) {
                    clashes.push(format!("{selector}: {one} and {two}"));
                }
            }
        }
    }
    assert!(clashes.is_empty(), "{} clashes\n{}", clashes.len(), clashes.join("\n"));
}
