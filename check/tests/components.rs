use otttter_components_check::cases::{Case, CASES};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

fn html(case: &Case) -> String {
    otttter_reactivity::Scope::new().render(|| (case.view)().to_string())
}

#[test]
fn every_component_renders_and_passes_the_accessibility_rules() {
    let mut broken = Vec::new();
    for case in CASES {
        let page = Page::parse(&html(case));
        assert!(page.elements.len() > 2, "{} draws nothing", case.slug);
        broken.extend(rules::problems(&page).into_iter().map(|problem| format!("{}: {problem}", case.slug)));
    }
    assert!(broken.is_empty(), "{} problems\n{}", broken.len(), broken.join("\n"));
}

#[test]
fn every_component_has_one_case() {
    let mut slugs: Vec<&str> = CASES.iter().map(|case| case.slug).collect();
    slugs.sort_unstable();
    slugs.dedup();
    assert_eq!(slugs.len(), CASES.len());
    assert!(slugs.len() >= 154, "{}", slugs.len());
}
