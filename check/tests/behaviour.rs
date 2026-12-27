#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::{upload, *};
use otttter_components_check::html::{Element, Page};

const BRIGHT: [&str; 6] = ["orange", "green", "emerald", "teal", "cyan", "sky"];

fn page(view: fn() -> Node) -> Page {
    Page::parse(&otttter_reactivity::Scope::new().render(|| view().to_string()))
}

fn at(page: &Page, wanted: impl Fn(&Element) -> bool) -> usize {
    page.all().find(|(_, element)| wanted(element)).map(|(at, _)| at).expect("the element is on the page")
}

fn one(page: &Page, wanted: impl Fn(&Element) -> bool) -> &Element {
    &page.elements[at(page, wanted)]
}

fn text_of(page: &Page, id: &str) -> String {
    page.text(page.by_id(id).expect("the id is on the page")).trim().to_string()
}

#[test]
fn a_dialog_takes_focus_and_reads_its_text() {
    let page = page(|| modal!("Delete project?", trigger: "Delete", text: "This cannot be undone.", yes: "Delete"));
    let dialog = one(&page, |element| element.role() == "dialog");
    assert!(dialog.has("autofocus") && dialog.attr("tabindex") == Some("-1"), "{}", dialog.describe());
    assert_eq!(text_of(&page, dialog.attr("aria-describedby").expect("described")), "This cannot be undone.");
}

#[test]
fn a_dialog_leaves_focus_to_a_child_that_asks_for_it() {
    let page = page(|| modal!("Invite", trigger: "Invite", input![autofocus: true, aria-label: "Email"]));
    let dialog = one(&page, |element| element.role() == "dialog");
    assert!(!dialog.has("autofocus") && !dialog.has("tabindex"), "{}", dialog.describe());
}

#[test]
fn an_open_dialog_without_a_title_is_named_and_keeps_focus_inside() {
    let page = page(|| {
        let open = state(true);
        modal!(open: open, p!["No title here"])
    });
    let dialog = one(&page, |element| element.role() == "dialog");
    assert_eq!(dialog.attr("aria-label"), Some("Dialog"));
    let end = format!("{}-end", dialog.attr("id").expect("an id"));
    assert!(page.by_id(&end).is_some());
    assert_eq!(page.all().filter(|(_, element)| element.tag == "span" && element.attr("tabindex") == Some("0")).count(), 2);
}

#[test]
fn a_popover_without_a_title_is_named_by_its_button() {
    let page = page(|| pop!(trigger: "Share", p!["Copy the link."]));
    let panel = one(&page, |element| element.has("popover"));
    assert_eq!(text_of(&page, panel.attr("aria-labelledby").expect("a label")), "Share");
}

#[test]
fn tabs_are_radio_buttons_that_point_at_their_panels() {
    let page = page(|| tabs!(labels: ["Overview", "Settings"], p!["One"], p!["Two"]));
    let group = one(&page, |element| element.role() == "radiogroup");
    assert_eq!(group.attr("aria-label"), Some("Tabs"));
    let radios: Vec<&Element> = page.all().map(|(_, element)| element).filter(|element| element.tag == "input").collect();
    assert_eq!(radios.len(), 2);
    for radio in radios {
        let panel = page.by_id(radio.attr("aria-controls").expect("a panel")).expect("the panel is on the page");
        assert_eq!(page.elements[panel].role(), "group");
    }
}

#[test]
fn an_error_is_tied_to_its_input() {
    let page = page(|| field!("Email", error: "Type your email", hint: "We never share it"));
    let input = one(&page, |element| element.tag == "input");
    assert_eq!(input.attr("aria-invalid"), Some("true"));
    assert_eq!(text_of(&page, input.attr("aria-describedby").expect("described")), "Type your email");
}

#[test]
fn a_label_given_by_the_app_replaces_the_built_in_one() {
    let page = page(|| searchbox!(aria-label: "Find a post"));
    let labels: Vec<&str> = one(&page, |element| element.tag == "input").attrs.iter().filter(|(name, _)| name == "aria-label").map(|(_, value)| value.as_str()).collect();
    assert_eq!(labels, ["Find a post"]);
}

#[test]
fn a_filled_sparkline_paints_with_its_own_gradient() {
    let page = page(|| spark!([4, 6, 5], area));
    let gradient = one(&page, |element| element.tag == "linearGradient").attr("id").expect("an id");
    assert_eq!(page.elements[page.by_id(gradient).expect("found")].tag, "linearGradient");
    let paint = format!("url(#{gradient})");
    assert!(page.all().any(|(_, element)| element.attr("fill") == Some(paint.as_str())));
}

#[test]
fn a_spinner_slows_down_for_people_who_want_less_motion() {
    let page = page(|| spinner!());
    assert!(page.all().any(|(_, element)| element.attr("class").is_some_and(|class| class.contains("motion-reduce:"))));
}

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> Page {
        Page::parse(&self.scope.render(self.view).to_string())
    }

    fn wake(&self) -> Page {
        self.draw();
        self.scope.run_effects();
        self.draw()
    }

    fn send(&self, event: &str, wanted: &str, value: &str) -> Page {
        let node = self.scope.render(self.view);
        let found = handler(&node, event, wanted).expect("a handler for the event");
        found.call(Event { value: value.into(), ..Event::default() });
        assert!(self.scope.is_dirty());
        self.draw()
    }
}

fn handler(node: &Node, event: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, event, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == event && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, event, wanted)),
        _ => None,
    }
}

fn people(count: usize) -> Vec<Vec<String>> {
    (0..count).map(|at| vec![format!("Person {at:05}"), (count - at).to_string()]).collect()
}

fn names(page: &Page) -> Vec<String> {
    page.all().filter(|(_, element)| element.attr("scope") == Some("row")).map(|(at, _)| page.text(at).trim().to_string()).collect()
}

fn says(page: &Page, wanted: &str) -> bool {
    page.elements.iter().flat_map(|element| &element.children).any(|child| matches!(child, otttter_components_check::html::Child::Text(text) if text.contains(wanted)))
}

fn long_table() -> Node {
    datatable!(cols: ["Name", "Rank"], rows: people(2_000), sortable, search, tr![th!["Total"], td!["2000"]])
}

#[test]
fn a_long_table_draws_every_row_until_the_browser_runs_it_and_then_one_page() {
    let live = Live::new(long_table);
    let first = live.draw();
    assert_eq!(names(&first).len(), 2_000);
    assert!(!one(&first, |element| element.tag == "table").has("aria-rowcount"));
    live.scope.run_effects();
    assert!(live.scope.is_dirty());
    let page = live.draw();
    live.scope.run_effects();
    assert!(!live.scope.is_dirty());
    assert_eq!(names(&page).len(), 100);
    assert_eq!(one(&page, |element| element.tag == "table").attr("aria-rowcount"), Some("2002"));
    let indexes: Vec<&str> = page.all().filter_map(|(_, element)| element.attr("aria-rowindex")).collect();
    assert_eq!((indexes.len(), indexes[0], indexes[1], indexes[100]), (101, "1", "2", "101"));
    assert!(says(&page, "Rows 1 to 100 of 2000"));
    assert_eq!(otttter_components_check::rules::problems(&page), Vec::<String>::new());
}

#[test]
fn pages_of_a_long_table_follow_the_sort_and_the_search() {
    let live = Live::new(long_table);
    live.wake();
    let second = live.send("click", "aria-label=\"Next page\"", "");
    assert_eq!(names(&second)[0], "Person 00100");
    assert_eq!(second.all().filter_map(|(_, element)| element.attr("aria-rowindex")).nth(1), Some("102"));
    let sorted = live.send("click", ">Rank<", "");
    assert_eq!((names(&sorted).len(), names(&sorted)[0].as_str()), (100, "Person 01999"));
    assert_eq!(one(&sorted, |element| element.attr("aria-sort") == Some("ascending")).tag, "th");
    let last = live.send("click", "aria-label=\"Page 20\"", "");
    assert_eq!(names(&last)[99], "Person 00000");
    assert!(says(&last, "Total") && !says(&sorted, "Total"));
    let found = live.send("input", "type=\"search\"", "person 0012");
    assert_eq!((names(&found).len(), names(&found)[0].replace(' ', "").as_str()), (10, "Person00129"));
    assert_eq!(found.all().filter(|(_, element)| element.tag == "mark").count(), 10);
    assert!(says(&found, "Rows 1 to 10 of 10") && found.all().all(|(_, element)| element.tag != "nav"));
}

#[test]
fn page_size_sets_the_rows_of_a_page_and_zero_draws_them_all() {
    let sized = page(|| datatable!(cols: ["Name", "Rank"], rows: people(30), page_size: 10));
    assert_eq!((names(&sized).len(), one(&sized, |element| element.tag == "table").attr("aria-rowcount")), (10, Some("31")));
    let whole = Live::new(|| datatable!(cols: ["Name", "Rank"], rows: people(600), page_size: 0)).wake();
    assert_eq!(names(&whole).len(), 600);
}

#[test]
fn a_short_table_stays_whole_and_brings_the_classes_its_pages_would_need() {
    let short = Live::new(|| datatable!(cols: ["Name", "Rank"], rows: people(500))).wake();
    assert_eq!(names(&short).len(), 500);
    assert!(short.all().all(|(_, element)| element.tag != "nav" && !element.has("aria-rowcount") && !element.has("aria-rowindex")));
    let classes = |page: &Page| page.all().filter(|(_, element)| element.tag != "svg").flat_map(|(_, element)| element.attr("class").unwrap_or_default().split_whitespace().map(str::to_string).collect::<Vec<_>>()).collect::<std::collections::BTreeSet<_>>();
    let long = Live::new(|| datatable!(cols: ["Name", "Rank"], rows: people(2_000))).wake();
    let missing: Vec<String> = classes(&long).difference(&classes(&short)).filter(|name| !name.starts_with("ot-tb")).cloned().collect();
    assert!(long.elements.iter().any(|element| element.tag == "style"));
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn a_combobox_with_thousands_of_options_draws_the_first_matches_and_the_picked_one() {
    fn cities(typed: &str) -> Page {
        let typed = typed.to_string();
        Page::parse(&otttter_reactivity::Scope::new().render(|| combo!("City", options: (0..3_000).map(|at| format!("City {at:04}")).collect::<Vec<_>>(), value: typed).to_string()))
    }
    let options = |page: &Page| page.all().filter(|(_, element)| element.role() == "option").map(|(_, element)| element.attr("data-value").unwrap_or_default().to_string()).collect::<Vec<_>>();
    let all = cities("");
    assert_eq!(options(&all).len(), 200);
    assert!(says(&all, "Showing 200 of 3000."));
    assert_eq!(options(&cities("city 299")).len(), 10);
    assert!(!says(&cities("city 299"), "Showing"));
    let picked = cities("City 2500");
    assert_eq!((options(&picked).len(), options(&picked)[200].as_str()), (201, "City 2500"));
    assert_eq!(one(&picked, |element| element.attr("aria-selected") == Some("true")).attr("data-value"), Some("City 2500"));
}

fn cities(count: usize) -> Vec<String> {
    (0..count).map(|at| format!("City {at:04}")).collect()
}

fn offered(page: &Page) -> Vec<String> {
    page.all().filter(|(_, element)| element.role() == "option").map(|(_, element)| element.attr("data-value").unwrap_or_default().to_string()).collect()
}

fn sent(page: &Page) -> String {
    one(page, |element| element.attr("name") == Some("city")).attr("value").unwrap_or_default().to_string()
}

fn problems(page: &Page) -> Vec<String> {
    otttter_components_check::rules::problems(page)
}

const SEARCH: &str = "role=\"combobox\"";

#[test]
fn a_select_with_thousands_of_options_draws_the_first_ones_and_the_picked_one() {
    let page = page(|| selectbox!("City", options: cities(3_000), value: "City 2500", name: "city"));
    let options = offered(&page);
    assert_eq!((options.len(), options[199].as_str(), options[200].as_str()), (201, "City 0199", "City 2500"));
    let picked = one(&page, |element| element.attr("aria-selected") == Some("true"));
    assert_eq!((picked.attr("aria-posinset"), picked.attr("aria-setsize")), (Some("2501"), Some("3000")));
    assert!(says(&page, "Showing 201 of 3000. Type more to narrow the list."));
    let trigger = at(&page, |element| element.attr("aria-haspopup") == Some("dialog"));
    assert_eq!((page.text(trigger).as_str(), sent(&page).as_str()), ("City 2500", "City 2500"));
    assert_eq!(page.all().filter(|(_, element)| element.has("autofocus")).map(|(_, element)| element.role()).collect::<Vec<_>>(), ["combobox"]);
    assert_eq!(problems(&page), Vec::<String>::new());
}

#[test]
fn the_search_of_a_long_select_covers_every_option_and_leaves_the_value_alone() {
    let live = Live::new(|| selectbox!("City", options: cities(3_000), value: "City 0001", name: "city"));
    live.draw();
    let found = live.send("input", SEARCH, "city 299");
    assert_eq!((offered(&found).len(), offered(&found)[9].as_str()), (10, "City 2999"));
    assert_eq!(one(&found, |element| element.role() == "option").attr("aria-setsize"), Some("10"));
    assert!(!says(&found, "Showing") && sent(&found) == "City 0001");
    let exact = live.send("input", SEARCH, "City 2995");
    assert_eq!(offered(&exact), ["City 2995"]);
    let nothing = live.send("input", SEARCH, "Atlantis");
    assert!(offered(&nothing).is_empty() && says(&nothing, "No options") && sent(&nothing) == "City 0001");
    live.send("input", SEARCH, "City 2995");
    let picked = live.send("click", "data-value=\"City 2995\"", "");
    assert_eq!(sent(&picked), "City 2995");
    let closed = live.send("toggle", "popover=\"auto\"", "");
    assert_eq!((offered(&closed).len(), offered(&closed)[200].as_str()), (201, "City 2995"));
}

#[test]
fn an_empty_list_of_choices_already_holds_the_classes_of_a_long_one() {
    let classes = |page: &Page| page.all().filter_map(|(_, element)| element.attr("class")).flat_map(str::split_whitespace).map(str::to_string).collect::<std::collections::BTreeSet<_>>();
    for (empty, long) in [
        (page(|| selectbox!("City", options: cities(0))), page(|| selectbox!("City", options: cities(3_000)))),
        (page(|| multiselect!("City", options: cities(0))), page(|| multiselect!("City", options: cities(3_000)))),
        (page(|| combo!("City", options: cities(0))), page(|| combo!("City", options: cities(3_000)))),
    ] {
        let (held, wanted) = (classes(&empty), classes(&long));
        assert_eq!(wanted.difference(&held).collect::<Vec<_>>(), Vec::<&String>::new());
    }
}

#[test]
fn a_select_stays_whole_up_to_five_hundred_options_and_with_page_size_zero() {
    for page in [
        page(|| selectbox!("City", options: cities(500), name: "city")),
        page(|| multiselect!("City", options: cities(500), name: "city")),
        page(|| selectbox!("City", options: cities(600), name: "city", page_size: 0)),
        page(|| multiselect!("City", options: cities(600), name: "city", page_size: 0)),
    ] {
        assert!(offered(&page).len() >= 500, "{}", offered(&page).len());
        assert!(page.all().all(|(_, element)| element.role() != "combobox" && element.role() != "dialog" && !element.has("aria-setsize")));
    }
    let sized = page(|| selectbox!("City", options: cities(30), page_size: 10));
    assert_eq!(offered(&sized).len(), 10);
}

#[test]
fn a_long_multiselect_keeps_what_is_chosen_while_the_list_is_narrowed() {
    let live = Live::new(|| multiselect!("City", options: cities(3_000), value: ["City 2500", "City 0002"], name: "city"));
    let first = live.draw();
    assert_eq!((offered(&first).len(), offered(&first)[200].as_str()), (201, "City 2500"));
    assert_eq!(one(&first, |element| element.role() == "listbox").attr("aria-multiselectable"), Some("true"));
    assert_eq!(problems(&first), Vec::<String>::new());
    let found = live.send("input", SEARCH, "city 299");
    assert_eq!((offered(&found).len(), sent(&found).as_str()), (10, "City 2500,City 0002"));
    let picked = live.send("click", "data-value=\"City 2991\"", "");
    assert_eq!(sent(&picked), "City 2500,City 0002,City 2991");
    assert!(picked.all().any(|(_, element)| element.attr("aria-label") == Some("Remove City 2500")));
    live.send("input", SEARCH, "");
    let dropped = live.send("click", "data-value=\"City 2500\"", "");
    assert_eq!((offered(&dropped).len(), sent(&dropped).as_str()), (201, "City 0002,City 2991"));
}

#[test]
fn thousands_of_chosen_values_are_all_sent_but_not_all_drawn() {
    let page = page(|| multiselect!("City", options: cities(3_000), value: cities(3_000), name: "city"));
    let chips = page.all().filter(|(_, element)| element.attr("aria-label").is_some_and(|label| label.starts_with("Remove "))).count();
    assert_eq!((chips, sent(&page).split(',').count()), (200, 3_000));
    assert!(says(&page, "and 2800 more"));
    assert_eq!(offered(&page).len(), 400);
}

fn folders(count: usize, files: usize) -> String {
    (0..count).map(|folder| format!("folder {folder}\n{}", (0..files).map(|file| format!("  file {folder}-{file}\n")).collect::<String>())).collect()
}

#[test]
fn a_tree_with_a_page_size_draws_a_branch_when_it_is_opened() {
    let live = Live::new(|| tree!(folders(300, 250), page_size: 100, label: "Files"));
    let shut = live.draw();
    let items = |page: &Page| page.all().filter(|(_, element)| element.tag == "li" && element.has("aria-setsize")).count();
    assert_eq!(items(&shut), 100);
    assert!(!says(&shut, "file 7-0") && says(&shut, "Show 100 more of 200"));
    assert_eq!(problems(&shut), Vec::<String>::new());
    let open = live.send("click", ">folder 7<", "");
    assert_eq!(items(&open), 200);
    assert!(says(&open, "file 7-99") && !says(&open, "file 7-100") && !says(&open, "file 8-0") && says(&open, "Show 100 more of 150"));
    let last = one(&open, |element| element.attr("aria-setsize") == Some("250") && element.attr("aria-posinset") == Some("100"));
    assert_eq!(last.tag, "li");
    assert_eq!(open.all().filter(|(_, element)| element.attr("aria-expanded") == Some("true")).count(), 1);
    live.send("click", "Show 100 more of 150", "");
    let whole = live.send("click", "Show 50 more of 50", "");
    assert!(says(&whole, "file 7-249") && items(&whole) == 350);
    assert_eq!(items(&live.send("click", ">folder 7<", "")), 100);
}

#[test]
fn branches_with_the_same_name_open_on_their_own() {
    let live = Live::new(|| tree!("src\n  one\nsrc\n  two\nsrc\n  three", page_size: 3));
    live.draw();
    let open = live.send("click", ">src<", "");
    assert!(says(&open, "one") && !says(&open, "two") && !says(&open, "three"));
}

#[test]
fn a_listing_with_a_page_size_turns_pages() {
    let live = Live::new(|| listing!(items: cities(1_999), page_size: 100, numbered, "The end"));
    let first = live.draw();
    let items = |page: &Page| page.all().filter(|(_, element)| element.tag == "li" && element.has("aria-posinset")).map(|(_, element)| element.attr("aria-posinset").unwrap_or_default().to_string()).collect::<Vec<_>>();
    assert_eq!((items(&first).len(), one(&first, |element| element.has("aria-setsize")).attr("aria-setsize")), (100, Some("2000")));
    assert!(says(&first, "Items 1 to 100 of 2000") && says(&first, "City 0099") && !says(&first, "City 0100"));
    assert_eq!(problems(&first), Vec::<String>::new());
    let second = live.send("click", "aria-label=\"Next page\"", "");
    assert_eq!((items(&second)[0].as_str(), says(&second, "City 0100")), ("101", true));
    let last = live.send("click", "aria-label=\"Page 20\"", "");
    assert_eq!((items(&last)[99].as_str(), says(&last, "The end")), ("2000", true));
}

#[test]
fn a_long_tree_or_listing_without_a_page_size_keeps_every_entry_and_may_grow() {
    let far = |page: &Page| page.all().filter(|(_, element)| element.attr("class").is_some_and(|class| class.contains("[content-visibility:auto]"))).count();
    let scope = otttter_reactivity::Scope::new();
    let draw = |count: usize| Page::parse(&scope.render(|| div![listing!(items: cities(count)), tree!(cities(count).join("\n"))]).to_string());
    for (count, wanted) in [(0, 0), (500, 0), (2_000, 4_000), (3, 0)] {
        let page = draw(count);
        assert_eq!(page.all().filter(|(_, element)| element.tag == "li").count(), count * 2);
        assert_eq!(far(&page), wanted);
    }
    let plain = page(|| div![listing!(items: cities(600), page_size: 0), tree!(cities(600).join("\n"), page_size: 0)]);
    assert_eq!((far(&plain), plain.all().filter(|(_, element)| element.tag == "li").count()), (0, 1_200));
}

fn count(page: &Page, wanted: impl Fn(&Element) -> bool) -> usize {
    page.all().filter(|(_, element)| wanted(element)).count()
}

fn values_of(page: &Page, name: &str) -> Vec<String> {
    page.all()
        .filter(|(_, element)| element.attr("name") == Some(name) && (element.attr("type") == Some("hidden") || element.has("checked")))
        .map(|(_, element)| element.attr("value").unwrap_or_default().to_string())
        .collect()
}

fn change(live: &Live, wanted: &str, value: &str, checked: bool) -> Page {
    let node = live.scope.render(live.view);
    handler(&node, "change", wanted).expect("a change handler").call(Event { value: value.into(), checked, ..Event::default() });
    live.draw()
}

fn far_ones(page: &Page) -> usize {
    count(page, |element| element.attr("class").is_some_and(|class| class.contains("[content-visibility:auto]")))
}

const NEXT: &str = "aria-label=\"Next page\"";

#[test]
fn a_long_group_of_checkboxes_turns_pages_and_sends_the_ticks_of_every_page() {
    let live = Live::new(|| checkgroup!("Cities", options: cities(250), value: ["City 0003", "City 0201"], name: "city", page_size: 100));
    let first = live.draw();
    assert_eq!(count(&first, |element| element.attr("type") == Some("checkbox")), 100);
    assert_eq!(values_of(&first, "city"), ["City 0003", "City 0201"]);
    assert_eq!(problems(&first), Vec::<String>::new());
    change(&live, "value=\"City 0005\"", "City 0005", true);
    let second = live.send("click", NEXT, "");
    assert!(says(&second, "City 0100") && !says(&second, "City 0099"));
    assert_eq!(values_of(&second, "city"), ["City 0003", "City 0005", "City 0201"]);
}

#[test]
fn a_long_group_of_radios_turns_pages_and_keeps_the_pick() {
    let live = Live::new(|| radios!("City", options: cities(250), value: "City 0003", name: "city", page_size: 100, required));
    let first = live.draw();
    assert_eq!((count(&first, |element| element.attr("type") == Some("radio")), values_of(&first, "city")), (100, vec!["City 0003".to_string()]));
    assert_eq!(problems(&first), Vec::<String>::new());
    let second = live.send("click", NEXT, "");
    assert_eq!(values_of(&second, "city"), ["City 0003"]);
    assert_eq!(count(&second, |element| element.attr("type") == Some("radio") && element.has("required")), 0);
    let picked = change(&live, "value=\"City 0101\"", "City 0101", true);
    assert_eq!(values_of(&picked, "city"), ["City 0101"]);
}

#[test]
fn long_lists_without_a_page_size_keep_every_entry_and_skip_the_layout_of_far_ones() {
    fn rows(count: usize) -> Vec<Vec<String>> {
        (0..count).map(|at| vec![format!("Event {at}"), "Monday".to_string()]).collect()
    }
    let drawn = |count: usize| Page::parse(&otttter_reactivity::Scope::new().render(|| div![checkgroup!("A", options: cities(count)), radios!("B", options: cities(count)), timeline!(items: rows(count)), facts!(rows: rows(count)), toc!(items: cities(count), hrefs: cities(count))]).to_string());
    assert_eq!(far_ones(&drawn(500)), 0);
    let long = drawn(600);
    assert_eq!(far_ones(&long), 3_000);
    assert_eq!(count(&long, |element| element.tag == "nav" && element.attr("aria-label").is_some_and(|label| label.contains("pages"))), 0);
    let off = page(|| div![checkgroup!("A", options: cities(600), page_size: 0), timeline!(items: rows(600), page_size: 0), facts!(rows: rows(600), page_size: 0)]);
    assert_eq!(far_ones(&off), 0);
}

#[test]
fn a_timeline_facts_and_contents_with_a_page_size_turn_pages() {
    for (view, first, second) in [
        ((|| timeline!(items: people(250), page_size: 100)) as fn() -> Node, "Person 00099", "Person 00100"),
        (|| facts!(rows: people(250), page_size: 100), "Person 00099", "Person 00100"),
        (|| toc!(items: cities(250), hrefs: cities(250), page_size: 100), "City 0099", "City 0100"),
    ] {
        let live = Live::new(view);
        let page = live.draw();
        assert!(says(&page, first) && !says(&page, second), "{first}");
        assert_eq!(problems(&page), Vec::<String>::new());
        let next = live.send("click", NEXT, "");
        assert!(says(&next, second) && !says(&next, first), "{second}");
    }
}

#[test]
fn a_long_gallery_draws_one_page_of_thumbs_once_awake_and_still_opens_every_picture() {
    fn pictures(count: usize) -> Vec<String> {
        (0..count).map(|at| format!("/{at}.jpg")).collect()
    }
    let thumbs = |page: &Page| count(page, |element| element.tag == "button" && element.attr("aria-haspopup") == Some("dialog"));
    let live = Live::new(|| gallery!(images: pictures(600)));
    assert_eq!(thumbs(&live.draw()), 600);
    let page = live.wake();
    assert_eq!(thumbs(&page), 100);
    assert!(says(&page, "Pictures 1 to 100 of 600"));
    assert!(one(&page, |element| element.role() == "dialog").attr("aria-label").is_some_and(|label| label.ends_with("of 600")));
    assert_eq!(thumbs(&live.send("click", "aria-label=\"Page 6\"", "")), 100);
    assert_eq!(thumbs(&Live::new(|| gallery!(images: pictures(600), page_size: 0)).wake()), 600);
    assert_eq!(count(&page, |element| element.tag == "img" && element.attr("loading") != Some("lazy")), 0);
    assert!(says(&page_of(|| gallery!(images: Vec::<String>::new(), empty: "No pictures")), "No pictures"));
}

fn page_of(view: fn() -> Node) -> Page {
    page(view)
}

fn board(cards: usize) -> Vec<Vec<String>> {
    vec![(0..cards).map(|at| format!("Card {at}")).collect(), vec!["Other".to_string()]]
}

#[test]
fn a_long_kanban_lane_draws_more_cards_when_asked_and_keeps_its_count() {
    let cards = |page: &Page| count(page, |element| element.attr("draggable") == Some("true"));
    let live = Live::new(|| kanban!(lanes: ["Todo", "Done"], cards: board(600)));
    assert_eq!(cards(&live.draw()), 601);
    let page = live.wake();
    assert_eq!(cards(&page), 101);
    assert!(says(&page, "600") && says(&page, "Show 100 more"));
    assert_eq!(problems(&page), Vec::<String>::new());
    assert_eq!(cards(&live.send("click", "Show 100 more", "")), 201);
    let moved = live.send("click", "aria-label=\"Move Card 199 down\"", "");
    assert_eq!(cards(&moved), 301);
    assert_eq!(cards(&Live::new(|| kanban!(lanes: ["Todo", "Done"], cards: board(600), page_size: 0)).wake()), 601);
    assert_eq!(cards(&Live::new(|| kanban!(lanes: ["Todo", "Done"], cards: board(60), page_size: 10)).draw()), 11);
}

#[test]
fn a_moved_card_keeps_the_focus_on_a_button_that_still_works() {
    use otttter_components::kit::kanban_focus;
    assert_eq!((kanban_focus("up", (0, 0), 3, 5), kanban_focus("up", (0, 1), 3, 5)), ("down", "up"));
    assert_eq!((kanban_focus("down", (0, 4), 3, 5), kanban_focus("left", (0, 2), 3, 5)), ("up", "right"));
    assert_eq!((kanban_focus("right", (2, 0), 3, 5), kanban_focus("right", (1, 0), 3, 5)), ("left", "right"));
}

#[test]
fn a_long_comparison_turns_pages_and_repeats_the_heading_of_the_group() {
    fn rows() -> Vec<Vec<String>> {
        let mut rows: Vec<Vec<String>> = (0..620).map(|at| vec![format!("Feature {at}"), "yes".to_string(), "no".to_string()]).collect();
        rows.insert(0, vec!["Basics".to_string()]);
        rows
    }
    let live = Live::new(|| compare!(plans: ["Hobby", "Pro"], rows: rows()));
    assert_eq!(names(&live.draw()).len(), 620);
    let page = live.wake();
    assert_eq!(names(&page).len(), 99);
    let second = live.send("click", NEXT, "");
    assert_eq!((names(&second).len(), names(&second)[0].as_str()), (100, "Feature 99"));
    assert_eq!(count(&second, |element| element.attr("scope") == Some("colgroup")), 1);
    assert_eq!(problems(&second), Vec::<String>::new());
    assert!(says(&page_of(|| compare!(plans: ["Hobby"], rows: Vec::<Vec<String>>::new(), empty: "Nothing to compare")), "Nothing to compare"));
}

fn wave(count: usize, peak: usize) -> Vec<f64> {
    (0..count).map(|at| if at == peak { 999.0 } else { (at as f64 / 40.0).sin() * 10.0 }).collect()
}

fn told(page: &Page) -> usize {
    names(page).len()
}

#[test]
fn a_thinned_chart_keeps_the_peak_of_every_series_and_every_event() {
    let long = page(|| linechart!(data: [wave(20_000, 5_001), wave(20_000, 15_003)], events: [("Launch", "7777")], refs: [("Middle", "median")]));
    assert!(told(&long) <= 600 && told(&long) > 500, "{}", told(&long));
    for wanted in ["5002", "15004", "7777", "1", "20000"] {
        assert!(names(&long).iter().any(|name| name == wanted), "{wanted}");
    }
    assert!(says(&long, "Launch"));
    assert_eq!(told(&page(|| linechart!(values: wave(900, 3), limit: 0))), 900);
    assert_eq!(told(&page(|| linechart!(values: wave(600, 3)))), 600);
    assert!(told(&page(|| linechart!(values: wave(900, 3), limit: 50))) <= 50);
}

#[test]
fn thinning_is_even_and_never_passes_the_limit() {
    use otttter_components::kit::chart::thin;
    let (a, b) = (wave(50_000, 31_337), wave(50_000, 7));
    let mut holes = a.clone();
    holes[12_345] = f64::NAN;
    for limit in [3, 4, 7, 50, 600] {
        for series in [vec![a.as_slice()], vec![a.as_slice(), b.as_slice()], vec![holes.as_slice(), b.as_slice(), a.as_slice()]] {
            let kept = thin(&series, 50_000, limit, &[400, 401]);
            assert!(kept.len() <= limit && kept[0] == 0 && *kept.last().expect("the last") == 49_999, "{limit} {}", kept.len());
            assert!(kept.windows(2).all(|pair| pair[0] < pair[1]));
        }
    }
    let kept = thin(&[&holes], 50_000, 600, &[]);
    assert!(kept.contains(&31_337) && kept.contains(&12_345));
    for quarter in 0..4 {
        let inside = kept.iter().filter(|at| (quarter * 12_500..(quarter + 1) * 12_500).contains(*at)).count();
        assert!((140..=160).contains(&inside), "{inside}");
    }
}

#[test]
fn stacked_totals_and_running_sums_survive_the_thinning() {
    let stacked = page(|| {
        let up: Vec<f64> = (0..5_000).map(|at| if at == 2_500 { 60.0 } else { 50.0 + f64::from(at % 20) }).collect();
        let rest: Vec<f64> = (0..5_000).map(|at| if at == 2_500 { 60.0 } else { 69.0 - f64::from(at % 20) - 10.0 }).collect();
        barchart!(data: [up, rest], stacked)
    });
    assert!(names(&stacked).iter().any(|name| name == "2501"));
    let sums = page(|| barchart!(values: (0..5_000).map(|_| 1.0).collect::<Vec<f64>>(), waterfall, total));
    assert!(says(&sums, "5,000"));
    let shown: f64 = sums.all().filter(|(_, element)| element.tag == "td").map(|(at, _)| sums.text(at).trim().replace(',', "").parse::<f64>().unwrap_or(0.0)).sum();
    assert_eq!(shown, 10_000.0);
}

#[test]
fn other_long_charts_keep_what_stands_out() {
    let bars = page(|| barchart!(values: wave(2_000, 1_234), horizontal));
    assert!(says(&bars, "999") && says(&bars, "of 2000"));
    let spots = page(|| scatter!(x: (0..9_000).map(f64::from).collect::<Vec<_>>(), y: wave(9_000, 4_321)));
    assert!(told(&spots) <= 2_000 && told(&spots) > 1_000, "{}", told(&spots));
    assert!(names(&spots).iter().any(|name| name == "#4322"));
    let prices = page(|| candles!(opens: wave(3_000, 0), highs: wave(3_000, 2_222), lows: wave(3_000, 0), closes: wave(3_000, 0)));
    assert_eq!(told(&prices), 600);
    assert!(says(&prices, "2221 – 2225") && says(&prices, "999"));
    let parts = page(|| donut!(values: (1..=900).map(f64::from).collect::<Vec<_>>()));
    assert!(says(&parts, "Other (401)") && says(&parts, "Part 900") && !says(&parts, "Part 12"));
    let tiles = page(|| treemap!(values: (1..=900).map(f64::from).collect::<Vec<_>>(), limit: 10));
    assert_eq!(told(&tiles), 10);
    let heat = page(|| heatmap!(values: wave(70_000, 41), cols: 7));
    let cells = count(&heat, |element| element.attr("title").is_some());
    assert!((4_000..=5_000).contains(&cells), "{cells}");
    assert!(heat.all().any(|(_, element)| element.attr("title").is_some_and(|title| title.contains("999"))));
}

#[test]
fn a_table_and_every_field_can_show_that_it_is_loading() {
    let table = page(|| datatable!(cols: ["Name", "Rank"], rows: Vec::<Vec<String>>::new(), loading));
    assert_eq!(one(&table, |element| element.tag == "table").attr("aria-busy"), Some("true"));
    assert!(says(&table, "Loading…"));
    assert_eq!(count(&table, |element| element.tag == "tr" && element.attr("aria-hidden") == Some("true") && !element.has("hidden")), 4);
    let ready = page(|| datatable!(cols: ["Name", "Rank"], rows: people(3), loading: false));
    assert!(!one(&ready, |element| element.tag == "table").has("aria-busy") && !says(&ready, "Loading…"));
    for (view, busy) in [
        ((|| field!("City", loading)) as fn() -> Node, true),
        (|| textbox!("City", loading), true),
        (|| selectbox!("City", options: Vec::<String>::new(), loading), true),
        (|| multiselect!("City", options: Vec::<String>::new(), loading), true),
        (|| combo!("City", options: Vec::<String>::new(), loading), true),
        (|| field!("City", loading: false), false),
        (|| selectbox!("City", options: ["Pune"], loading: false), false),
    ] {
        let page = page(view);
        assert_eq!((count(&page, |element| element.attr("aria-busy") == Some("true")), says(&page, "Loading…")), (usize::from(busy), busy));
        assert_eq!(problems(&page), Vec::<String>::new());
    }
}

#[test]
fn every_group_of_choices_ties_its_error_to_its_control() {
    for view in [
        (|| checkgroup!("Extras", options: ["Bag"], error: "Pick one")) as fn() -> Node,
        || radios!("Plan", options: ["Free"], error: "Pick one"),
        || check!("Terms", error: "Pick one"),
        || switch!("Wi-Fi", error: "Pick one"),
        || upload!("Photo", error: "Pick one"),
        || tags!("Skills", error: "Pick one"),
        || shipping!(options: ["Standard"], error: "Pick one"),
        || payment!(options: ["Card"], error: "Pick one"),
    ] {
        let page = page(view);
        let control = one(&page, |element| element.attr("aria-invalid") == Some("true"));
        let ids = control.attr("aria-describedby").expect("described");
        assert!(ids.split_whitespace().any(|id| text_of(&page, id) == "Pick one"), "{}", control.describe());
        assert_eq!(problems(&page), Vec::<String>::new());
    }
}

#[test]
fn every_list_can_say_that_it_is_empty() {
    fn none() -> Vec<String> {
        Vec::new()
    }
    for view in [
        (|| listing!(items: none(), empty: "Nothing here")) as fn() -> Node,
        || tree!("", empty: "Nothing here"),
        || checkgroup!("A", options: none(), empty: "Nothing here"),
        || radios!("A", options: none(), empty: "Nothing here"),
        || timeline!(items: Vec::<Vec<String>>::new(), empty: "Nothing here"),
        || facts!(rows: Vec::<Vec<String>>::new(), empty: "Nothing here"),
        || selectbox!("A", options: none(), empty: "Nothing here"),
    ] {
        let page = page(view);
        assert!(says(&page, "Nothing here"));
        assert_eq!(problems(&page), Vec::<String>::new());
    }
    assert!(!says(&page(|| listing!(items: ["One"], empty: "Nothing here")), "Nothing here"));
}

#[test]
fn a_heading_level_can_be_chosen_and_stays_as_it_was_without_one() {
    let level = |page: &Page| page.all().find(|(_, element)| element.tag.len() == 2 && element.tag.starts_with('h') && element.tag != "hr").map(|(_, element)| element.tag.clone()).expect("a heading");
    assert_eq!(level(&page(|| card!(title: "Plan", level: 5))), "h5");
    assert_eq!(level(&page(|| empty!("Nothing", level: 2))), "h2");
    assert_eq!(level(&page(|| empty!("Nothing"))), "h3");
}

#[test]
fn a_csv_is_saved_by_a_button_and_not_by_a_blocked_link() {
    let page = page(|| linechart!([3, 5, 2], export));
    assert_eq!(one(&page, |element| element.attr("aria-label") == Some("Download CSV")).tag, "button");
    assert!(page.all().all(|(_, element)| !element.attr("href").is_some_and(|href| href.contains("blocked"))));
}

#[test]
fn a_toggle_group_presses_several_buttons_and_sends_them() {
    let live = Live::new(|| toggles!(label: "Text style", options: ["Bold", "Italic", "Strike"], value: ["Strike"], name: "style"));
    let first = live.draw();
    assert_eq!(one(&first, |element| element.role() == "group").attr("aria-label"), Some("Text style"));
    assert_eq!(values_of(&first, "style"), ["Strike"]);
    assert_eq!(values_of(&live.send("click", ">Bold<", ""), "style"), ["Bold", "Strike"]);
    let off = live.send("click", ">Strike<", "");
    assert_eq!((values_of(&off, "style"), count(&off, |element| element.attr("aria-pressed") == Some("true"))), (vec!["Bold".to_string()], 1));
}

#[test]
fn an_error_summary_links_to_the_fields_and_hides_without_errors() {
    let shown = page(|| errors!("There is a problem", items: [["Type your email", "email"]], level: 3));
    let summary = one(&shown, |element| element.role() == "alert");
    assert_eq!((text_of(&shown, summary.attr("aria-labelledby").expect("named")).as_str(), summary.has("hidden")), ("There is a problem", false));
    assert_eq!(one(&shown, |element| element.tag == "a").attr("href"), Some("#email"));
    assert_eq!(count(&shown, |element| element.tag == "h3"), 1);
    assert!(one(&page(|| errors!(items: Vec::<Vec<String>>::new())), |element| element.role() == "alert").has("hidden"));
}

#[test]
fn a_skip_link_goes_to_the_main_part() {
    assert_eq!(one(&page(|| skiplink!()), |element| element.tag == "a").attr("href"), Some("#main"));
    let own = page(|| skiplink!("Skip the menu", to: "#posts"));
    assert_eq!(one(&own, |element| element.tag == "a").attr("href"), Some("#posts"));
    assert!(says(&own, "Skip the menu"));
}

#[test]
fn white_text_only_sits_on_dark_enough_colors() {
    let palette = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../src/palette.rs")).expect("the palette");
    let mut seen = 0;
    for line in palette.lines().filter(|line| line.contains("text-white") && !line.contains("stone-950") && !line.contains("dark:text-white")) {
        for class in line.split([' ', '"']) {
            let paint = class.rsplit(':').next().unwrap_or(class);
            let Some((hue, step)) = ["bg-", "from-", "to-"].iter().find_map(|start| paint.strip_prefix(start)).and_then(|rest| rest.rsplit_once('-')) else { continue };
            let Ok(step) = step.parse::<u32>() else { continue };
            let least = if BRIGHT.contains(&hue) { 700 } else if class.starts_with("dark:") { 500 } else { 600 };
            assert!(step >= least, "{class} is too light for white text: {line}");
            seen += 1;
        }
    }
    assert!(seen > 100, "{seen}");
}

#[test]
fn bright_colors_use_their_darker_ink_on_a_soft_ground() {
    let palette = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../src/palette.rs")).expect("the palette");
    for hue in ["orange", "amber", "yellow", "lime", "green"] {
        assert!(palette.contains(&format!("    ink: \"text-{hue}-800 dark:text-{hue}-300\"")), "{hue}");
    }
}

#[test]
fn words_for_screen_readers_stay_inside_the_scroll_box() {
    let table = page(|| compare!(plans: ["Hobby", "Pro"], rows: [["Seats", "yes", "no"]]));
    let board = page(|| kanban!(lanes: ["Todo", "Done"], cards: [vec!["A"], vec!["B"]]));
    for page in [table, board] {
        let boxes: Vec<&str> = page.all().filter_map(|(_, element)| element.attr("class")).filter(|class| class.split(' ').any(|one| one == "overflow-x-auto")).collect();
        assert!(!boxes.is_empty() && boxes.iter().all(|class| class.split(' ').any(|one| one == "relative")), "{boxes:?}");
    }
}

#[test]
fn faint_text_and_remembered_widths_stay_out_of_the_kit() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../src/kit");
    let mut left = vec![std::path::PathBuf::from(folder)];
    while let Some(path) = left.pop() {
        if path.is_dir() {
            left.extend(std::fs::read_dir(&path).expect("the kit").map(|entry| entry.expect("a file").path()));
            continue;
        }
        let code = std::fs::read_to_string(&path).expect("readable");
        for (row, line) in code.lines().enumerate() {
            for faint in ["text-stone-400 dark:text-stone-500", "text-xs text-stone-400", " data-[outside=true]:text-stone-400 ", "text-center text-xs text-stone-500 dark:border-white/10", "ink:var(--color-\", $h, \"-600)"] {
                assert!(!line.contains(faint), "{}:{} uses {faint}", path.display(), row + 1);
            }
            assert!(!line.contains("[content-visibility:auto]") || line.contains("min-w-0"), "{}:{} keeps an old width", path.display(), row + 1);
        }
    }
}

#[test]
fn a_value_decides_whether_a_control_is_disabled_required_or_read_only() {
    let off: [fn(bool) -> Node; 14] = [
        |on| toggles!("Style", options: ["Bold"], disabled: on),
        |on| toggle!("Bold", disabled: on),
        |on| checkgroup!("Extras", options: ["Bag"], disabled: on),
        |on| radios!("Plan", options: ["Free"], disabled: on),
        |on| check!("Terms", disabled: on),
        |on| field!("City", disabled: on),
        |on| textbox!("About", disabled: on),
        |on| selectbox!("City", options: ["Pune"], disabled: on),
        |on| stepper!("Seats", disabled: on),
        |on| tags!("Skills", disabled: on),
        |on| upload!("Photo", disabled: on),
        |on| shipping!(options: ["Standard"], disabled: on),
        |on| btn!("Save", disabled: on),
        |on| fab!("New", disabled: on),
    ];
    for view in off {
        let stopped = |on: bool| count(&drawn(|| view(on)), |element| element.has("disabled"));
        assert_eq!(stopped(false), 0);
        assert!(stopped(true) > 0);
    }
    let marked = |on: bool| drawn(|| field!("City", required: on, readonly: on));
    assert_eq!(count(&marked(true), |element| element.has("required") && element.has("readonly")), 1);
    assert_eq!(count(&marked(false), |element| element.has("required") || element.has("readonly")), 0);
}

fn drawn(view: impl Fn() -> Node) -> Page {
    Page::parse(&otttter_reactivity::Scope::new().render(|| view().to_string()))
}
