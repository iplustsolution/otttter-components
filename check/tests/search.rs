#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::search::{added, closest, flipped, half_token, holds, keycap, parts, rank, step, tokens};
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn open(view: fn() -> Node) -> Live {
        let live = Live::new(view);
        live.draw();
        live.fire("focus", "<input", Event::default());
        live
    }

    fn draw(&self) -> String {
        for _ in 0..5 {
            self.scope.render(self.view);
            self.scope.run_effects();
        }
        let page = self.scope.render(self.view).to_string();
        let problems = rules::problems(&Page::parse(&page));
        assert!(problems.is_empty(), "{}", problems.join("\n"));
        page
    }

    fn fire(&self, name: &str, wanted: &str, event: Event) -> String {
        let node = self.scope.render(self.view);
        handler(&node, name, wanted).expect("a handler").call(event);
        self.draw()
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", "<input", Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, key: &str) -> String {
        self.fire("keydown", "<input", Event { key: key.into(), ..Event::default() })
    }

    fn click(&self, wanted: &str) -> String {
        self.fire("click", wanted, Event::default())
    }
}

fn handler(node: &Node, name: &str, wanted: &str) -> Option<otttter::EventHandler> {
    match node {
        Node::Element { attrs, children, .. } => children.iter().find_map(|child| handler(child, name, wanted)).or_else(|| {
            attrs.iter().find_map(|attr| match &attr.value {
                otttter::Value::Handler(found) if attr.name == name && node.to_string().contains(wanted) => Some(found.clone()),
                _ => None,
            })
        }),
        Node::Fragment(children) => children.iter().find_map(|child| handler(child, name, wanted)),
        _ => None,
    }
}

fn plain(page: &str) -> String {
    let (mut out, mut inside, mut style) = (String::new(), false, false);
    for part in page.split_inclusive('>') {
        let (text, tag) = part.split_once('<').unwrap_or((part, ""));
        if !style {
            out.push_str(text);
        }
        inside |= !tag.is_empty();
        style = tag.starts_with("style") || (style && !tag.starts_with("/style"));
    }
    assert!(inside);
    out
}

fn value(page: &str) -> String {
    let input = page.split("<input").nth(1).unwrap_or_default().split('>').next().unwrap_or_default();
    input.split(" value=\"").nth(1).unwrap_or_default().split('"').next().unwrap_or_default().to_string()
}

fn active(page: &str) -> String {
    let row = page.split("class=\"ot-sr-item\"").skip(1).find(|row| row.split('>').next().is_some_and(|tag| tag.contains("aria-selected=\"true\""))).unwrap_or_default();
    plain(&format!("<i{}", row.split("ot-sr-go").next().and_then(|row| row.rsplit_once('<')).map_or("", |(row, _)| row)))
}

fn order(typed: &str, names: &[&str]) -> Vec<String> {
    let mut found: Vec<(usize, &str)> = names.iter().filter_map(|name| rank(&hit(*name), typed).map(|(cost, _)| (cost, *name))).collect();
    found.sort_by_key(|(cost, _)| *cost);
    found.into_iter().map(|(_, name)| name.to_string()).collect()
}

fn lit(name: &str, typed: &str) -> String {
    let (_, spots) = rank(&hit(name), typed).expect("a match");
    parts(name, &spots).into_iter().map(|(on, part)| if on { format!("[{part}]") } else { part }).collect()
}

fn strings(all: &[&str]) -> Vec<String> {
    all.iter().map(ToString::to_string).collect()
}

#[test]
fn the_best_match_comes_first() {
    assert_eq!(order("doc", &["My document", "Undocked", "Doc", "Docs"]), ["Doc", "Docs", "My document", "Undocked"]);
    assert_eq!(order("ada love", &["Ada Lovelace", "Lovely Ada", "Ada"]), ["Ada Lovelace", "Lovely Ada"]);
    assert_eq!(order("gsd", &["Get started docs", "Grid"]), ["Get started docs"]);
    assert!(order("zebra", &["Apple"]).is_empty());
}

#[test]
fn small_typing_mistakes_are_forgiven() {
    for (typed, name) in [("settigns", "Settings"), ("dcoument", "Document"), ("calender", "Calendar"), ("jose", "José Muñoz"), ("munoz", "José Muñoz"), ("ÉCOLE", "ecole")] {
        assert_eq!(order(typed, &[name]), [name], "{typed}");
    }
    assert!(order("cat", &["Car"]).is_empty());
    assert!(order("table", &["Stable"]).len() == 1);
    assert!(order("house", &["Mouse trap"]).len() == 1);
    assert!(order("house", &["Grouse"]).is_empty());
}

#[test]
fn matched_letters_are_marked() {
    assert_eq!(lit("Dark mode", "mo"), "Dark [mo]de");
    assert_eq!(lit("José Muñoz", "munoz"), "José [Muñoz]");
    assert_eq!(lit("Get started docs", "gsd"), "[G]et [s]tarted [d]ocs");
    assert_eq!(lit("Dark mode", "mode dark"), "[Dark] [mode]");
    let (_, spots) = rank(&hit("Moon").words("night"), "night").expect("found by its extra words");
    assert!(spots.is_empty());
}

#[test]
fn hidden_text_does_not_bring_noise() {
    let one = hit("Design handbook").note("Colour and spacing").tag("from:ada");
    assert!(rank(&one, "ro").is_none());
    assert!(rank(&one, "from").is_none());
    assert!(rank(&one, "ad").is_some());
    assert!(rank(&one, "spacing").is_some());
}

#[test]
fn a_near_name_is_offered() {
    let names = ["Routing", "Getting started", "Dark mode"];
    assert_eq!(closest("ruoitng", names.into_iter()).as_deref(), Some("Routing"));
    assert_eq!(closest("startd", names.into_iter()).as_deref(), Some("Getting started"));
    assert_eq!(closest("xylophone", names.into_iter()), None);
    assert_eq!(closest("ab", names.into_iter()), None);
}

#[test]
fn filters_are_read_from_the_text() {
    let keys = strings(&["type", "from"]);
    assert_eq!(tokens("type:pdf report", &keys, false), (strings(&["type:pdf"]), "report".into()));
    assert_eq!(tokens("type:pdf", &keys, false), (Vec::new(), "type:pdf".into()));
    assert_eq!(tokens("type:pdf", &keys, true), (strings(&["type:pdf"]), String::new()));
    assert_eq!(tokens("a from:\"ada l\" b", &keys, false), (strings(&["from:ada l"]), "a b".into()));
    assert_eq!(tokens("at 10:30 today ", &keys, false), (Vec::new(), "at 10:30 today ".into()));
    assert_eq!(half_token("report TYPE:p", &keys), Some(("report ", "type", "p")));
    assert_eq!(half_token("report", &keys), None);
    assert_eq!(added(&strings(&["a"]), "A"), strings(&["a"]));
    assert_eq!(flipped(&strings(&["a", "b"]), "a"), strings(&["b"]));
    assert_eq!(flipped(&strings(&["b"]), "a"), strings(&["b", "a"]));
}

#[test]
fn filters_of_one_kind_add_up_and_two_kinds_narrow() {
    let file = hit("Handbook").tag("type:pdf").tag("from:ada").group("Files");
    for (filters, held) in [(&["type:pdf"][..], true), (&["type:doc", "type:pdf"], true), (&["type:pdf", "from:grace"], false), (&["Files"], true), (&["People"], false), (&[], true)] {
        assert_eq!(holds(&file, &strings(filters)), held, "{filters:?}");
    }
}

#[test]
fn the_keys_walk_a_list_and_a_grid() {
    assert_eq!(step("ArrowDown", None, 5, 1), Some(0));
    assert_eq!(step("ArrowUp", None, 5, 1), Some(4));
    assert_eq!(step("ArrowDown", Some(4), 5, 1), Some(0));
    assert_eq!(step("End", Some(1), 5, 1), Some(4));
    assert_eq!(step("Home", None, 5, 1), None);
    assert_eq!(step("ArrowRight", Some(1), 5, 1), None);
    assert_eq!(step("ArrowDown", Some(1), 5, 3), Some(4));
    assert_eq!(step("ArrowRight", Some(1), 5, 3), Some(2));
    assert_eq!(step("ArrowDown", None, 0, 1), None);
}

#[test]
fn shortcut_badges_fit_the_computer() {
    assert_eq!(keycap("mod+k", true), "⌘K");
    assert_eq!(keycap("mod+k, /", false), "Ctrl K");
    assert_eq!(keycap("/", true), "/");
    assert_eq!(keycap("shift+alt+p", true), "⇧⌥P");
}

fn docs() -> Vec<Hit> {
    vec![
        hit("Getting started").note("First steps").group("Docs").tag("type:guide").to("/start"),
        hit("Routing").note("Files become pages").group("Docs").tag("type:guide"),
        hit("Ada Lovelace").note("Engineering").group("People").badge("Online"),
        hit("Handbook").group("Files").tag("type:pdf"),
    ]
}

fn site() -> Node {
    let said = state(String::from("-"));
    let recents = state(strings(&["old one", "older one"]));
    let filters = state(Vec::<String>::new());
    div![
        b![said.get()],
        i![filters.get().join("|")],
        searchbox!("Find", results: docs(), actions: [hit("New project").run(move || said.set("made".into()))], recents: recents, trending: ["Icons"], tokens: [("type", "guide, pdf")], filters: filters, facets: ["type:pdf"], took: 4,
            scopes: ["All", "Docs", "People"], sorts: ["Best", "Newest"], all: move |text| said.set(format!("all {text}")), onpick: move |one| said.set(format!("picked {one}")), enter: move |text| said.set(format!("sent {text}")), preview, complete),
    ]
}

#[test]
fn the_panel_opens_with_recent_searches_and_ideas() {
    let live = Live::new(site);
    let page = live.draw();
    assert!(!page.contains("role=\"listbox\" aria-label=\"Search results\"") && page.contains("aria-expanded=\"false\""));
    let page = live.fire("focus", "<input", Event::default());
    for part in ["old one", "Icons", "type:", "New project", "Clear all", "aria-expanded=\"true\""] {
        assert!(page.contains(part), "{part}");
    }
    let page = live.click("Clear all");
    assert!(!page.contains("old one") && !page.contains("Clear all"));
}

#[test]
fn a_recent_search_can_be_removed_alone() {
    let live = Live::open(site);
    live.key("ArrowDown");
    let page = live.fire("keydown", "<input", Event { key: "Delete".into(), shift: true, ..Event::default() });
    assert!(!plain(&page).contains("old one") && plain(&page).contains("older one"));
}

#[test]
fn typing_ranks_counts_and_picks() {
    let live = Live::open(site);
    let page = live.typed("rout");
    let words = plain(&page);
    assert!(words.contains("1 result · 4 ms") && words.contains("Routing") && !words.contains("Ada Lovelace"), "{words}");
    assert!(page.contains("<mark") && page.contains("ot-ghost"));
    let page = live.key("ArrowDown");
    assert!(active(&page).contains("Routing"), "{}", active(&page));
    let page = live.key("Enter");
    assert!(page.contains("<b>picked Routing</b>") && page.contains("aria-expanded=\"false\""));
    assert_eq!(value(&page), "Routing");
}

#[test]
fn enter_without_a_choice_sends_the_text() {
    let live = Live::open(site);
    live.typed("pages");
    let page = live.key("Enter");
    assert!(page.contains("<b>sent pages</b>"));
    let page = live.fire("focus", "<input", Event::default());
    assert_eq!(value(&page), "pages");
    live.typed("");
    assert!(plain(&live.draw()).contains("pagesold one"));
}

#[test]
fn see_all_and_actions_run() {
    let live = Live::open(site);
    assert!(plain(&live.typed("ing")).contains("See all 3 results"));
    live.key("ArrowUp");
    assert!(live.key("Enter").contains("<b>all ing</b>"));
    live.typed("new");
    live.key("ArrowDown");
    assert!(live.key("Enter").contains("<b>picked New project</b>"));
}

#[test]
fn tokens_become_chips() {
    let live = Live::open(site);
    assert!(plain(&live.typed("type:p")).contains("pdf"));
    let page = live.typed("type:pdf ");
    assert!(page.contains("<i>type:pdf</i>") && page.contains("aria-label=\"Remove type:pdf\""));
    assert_eq!(value(&page), "");
    assert!(plain(&page).contains("Handbook") && !plain(&page).contains("Routing"));
    let page = live.key("Backspace");
    assert!(page.contains("<i></i>"));
    live.click("type=\"button\" aria-pressed=\"false\"");
    live.typed("type:");
    live.key("ArrowDown");
    assert!(live.key("Enter").contains("type:guide"));
}

#[test]
fn escape_closes_first_and_empties_second() {
    let live = Live::open(site);
    live.typed("rout");
    let page = live.key("Escape");
    assert!(page.contains("aria-expanded=\"false\"") && value(&page) == "rout");
    assert_eq!(value(&live.key("Escape")), "");
}

#[test]
fn tab_takes_the_faint_ending() {
    let live = Live::open(site);
    live.typed("rou");
    assert_eq!(value(&live.key("Tab")), "Routing");
}

#[test]
fn a_scope_keeps_its_own() {
    let live = Live::open(site);
    live.typed("ing");
    assert!(plain(&live.draw()).contains("Ada Lovelace"));
    let page = live.click("role=\"option\" aria-selected=\"false\"");
    assert!(!page.is_empty());
    assert!(page.contains("Search in"));
}

fn empty() -> Node {
    let said = state(String::from("-"));
    div![b![said.get()], searchbox!("Find", results: docs(), empty_button: "Ask us", onempty: move |text| said.set(format!("help {text}")), min: 3)]
}

#[test]
fn nothing_found_helps_you_on() {
    let live = Live::open(empty);
    assert!(plain(&live.typed("ro")).contains("Type 1 more letter"));
    let words = plain(&live.typed("ruotnig"));
    assert!(words.contains("No results for “ruotnig”") && words.contains("Did you mean") && words.contains("Routing"), "{words}");
    assert!(live.click("Ask us").contains("<b>help ruotnig</b>"));
    assert_eq!(value(&live.click("<button class=\"ot-sr-mean")), "Routing");
}

fn server() -> Node {
    searchbox!("Find", remote, results: Vec::<Hit>::new(), loading: true)
}

#[test]
fn loading_shows_bones() {
    let page = Live::open(server).typed("ada");
    assert!(page.contains("ot-sr-bone") && plain(&page).contains("Searching…") && page.contains("data-busy=\"true\""));
}

fn mind() -> Node {
    let answer = state(String::new());
    searchbox!("Find", ask: move |text| answer.set(format!("About {text}")), answer: answer.get(), sources: docs(), questions: ["Is it free?"], results: docs())
}

#[test]
fn a_question_gets_an_answer_and_sources() {
    let live = Live::open(mind);
    assert!(plain(&live.click("aria-label=\"Ask AI\"")).contains("Is it free?"));
    live.typed("routes");
    let page = live.key("Enter");
    assert!(page.contains("data-ask=\"true\"") && plain(&page).contains("About routes") && plain(&page).contains("Getting started"));
}

fn wait() -> Node {
    let said = state(String::from("-"));
    div![b![said.get()], searchbox!("Find", on_enter, results: docs(), settle: move |text| said.set(text))]
}

#[test]
fn a_search_can_wait_for_enter() {
    let live = Live::open(wait);
    let page = live.typed("rout");
    assert!(plain(&page).contains("Press Enter to search") && !plain(&page).contains("Files become pages"));
    let page = live.key("Enter");
    assert!(page.contains("<b>rout</b>") && plain(&page).contains("Files become pages"));
}

fn suggest() -> Node {
    let city = state(String::new());
    div![b![city.get()], searchbox!("City", bind: city, suggest: ["Paris", "Porto"], first)]
}

#[test]
fn suggestions_fill_your_state() {
    let live = Live::open(suggest);
    live.typed("po");
    assert!(live.key("Enter").contains("<b>Porto</b>"));
}

macro_rules! row {
    ($($word:ident)*) => {
        div![$(searchbox!("Find", $word, results: docs(), browse),)*]
    };
}

fn looks() -> Node {
    div![
        row!(hero header sidebar toolbar appbar), row!(grid compact preview overlay full), row!(glow neon beam aurora holo), row!(cyber clay crystal orbit glass), row!(fold pill xs xl disabled),
        searchbox!("Words", voice, image: move |_| {}, scan: move |_| {}, hotkey: "mod+k", side: "right", width: 40, columns: 2, grid, limit: 3, total: 90, results: docs()),
    ]
}

#[test]
fn every_look_draws_on_one_page() {
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| otttter_reactivity::Scope::new().render(|| div![looks(), looks()].to_string())).expect("a thread").join().expect("it fits");
    assert_eq!(page.matches("class=\"ot-sr ").count(), 52);
    assert!(page.contains("Search with a picture") && page.contains("Scan a code") && page.contains("Ctrl K"));
}

fn light() -> Node {
    div![(0..2).map(|at| searchbox!(placeholder: format!("Search {at}"))).collect::<Vec<Node>>()]
}

#[test]
fn the_plain_box_stays_light_and_may_sit_in_a_loop() {
    let page = Live::new(light).draw();
    assert!(page.contains("type=\"search\"") && !page.contains("<style"));
}
