#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::sect::bell;
use otttter_components::kit::side::words::{word, SideWord};
use otttter_components::kit::side::{acted, Deed, Kit, Mood, Out, Poke};
use otttter_components::kit::tick::ticker;
use otttter_components::kit::Sidebar;
use otttter_components::{btn, icons, navgroup, navlink, sidebar, sidegroup, sideitem, sideline, SideRows};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const LANGS: [&str; 15] = ["en", "es", "fr", "de", "it", "pt", "nl", "pl", "tr", "ru", "hi", "ar", "ja", "zh", "ko"];

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
        assert!(!css.contains("@shut") && !css.contains("@mini") && !css.contains("@hot>") && !css.contains("@fly"));
    }
    page
}

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out.push_str(before);
        rest = after.split_once("</style>").map_or("", |(_, after)| after);
    }
    out + rest
}

fn rows() -> SideRows {
    [
        sideitem("Home").href("/"),
        sideitem("Projects").rows([sideitem("Website").href("/projects/web"), sideitem("App").href("/projects/app").words("mobile phone")]),
        sidegroup("Team", [sideitem("Ada").href("/ada"), sideitem("Board").action(icons::plus(), "Add a card"), sideitem("Secret").href("/secret").locked("Ask an admin")]).collapsible(),
        sideitem("Settings").href("/settings").rows([sideitem("Billing").href("/settings/billing")]),
    ]
    .into()
}

struct Lab {
    kit: Kit,
    mood: Mood,
    mini: bool,
    heard: Rc<RefCell<Vec<String>>>,
}

impl Lab {
    fn new(words: &[&'static str], change: impl FnOnce(&mut Sidebar<String>)) -> Lab {
        let heard = Rc::new(RefCell::new(Vec::new()));
        let ear = || Rc::clone(&heard);
        let mut p = Sidebar::<String>::default();
        p.look.words.extend_from_slice(words);
        p.look.id = Some("s".into());
        p.items = Some(rows());
        let (pick, act, small, size, pins, space) = (ear(), ear(), ear(), ear(), ear(), ear());
        p.onpick = Some(teller(move |id: String| pick.borrow_mut().push(format!("pick {id}"))));
        p.onaction = Some(acted(move |id, name| act.borrow_mut().push(format!("act {id} {name}"))));
        p.oncollapse = Some(ticker(move |on: bool| small.borrow_mut().push(format!("small {on}"))));
        p.onresize = Some(bell(move |wide: f64| size.borrow_mut().push(format!("wide {wide}"))));
        p.onpins = Some(bell(move |all: Vec<String>| pins.borrow_mut().push(format!("pins {}", all.join(",")))));
        p.onspace = Some(teller(move |id: String| space.borrow_mut().push(format!("space {id}"))));
        change(&mut p);
        let mini = p.look.has("mini");
        let (kit, _) = Kit::new(p, "7", true);
        Lab { kit, mood: Mood::default(), mini, heard }
    }

    fn act(&mut self, deed: Deed, poke: Poke) -> Out {
        let mut out = self.kit.act(&mut self.mood, self.mini, &deed, &poke);
        for call in std::mem::take(&mut out.calls) {
            call();
        }
        self.mini = out.mini.unwrap_or(self.mini);
        out
    }

    fn at(&self, key: &str) -> usize {
        self.kit.at(key).unwrap_or_else(|| panic!("no row {key}"))
    }

    fn heard(&self) -> Vec<String> {
        std::mem::take(&mut *self.heard.borrow_mut())
    }
}

fn desk() -> Poke {
    Poke { wide: 1200.0, ..Poke::default() }
}

fn phone() -> Poke {
    Poke { wide: 390.0, ..Poke::default() }
}

fn press(key: &str) -> Poke {
    Poke { key: key.into(), ..desk() }
}

fn typed(value: &str) -> Poke {
    Poke { value: value.into(), ..desk() }
}

fn at(x: f64) -> Poke {
    Poke { x, buttons: 1, ..desk() }
}

#[test]
fn plain_sidebars_need_no_browser_code() {
    let html = page(|| {
        div![
            sidebar!(title: "Docs", navgroup!("Start", navlink!("Install", "/docs/install"))),
            sidebar!(brand: "Acme", collapse, peek, spaces: ["Acme", "Globex"], user: "Ada", user_menu: ["Profile"], items: [sideitem("Work").rows(["One", "Two"]), sideitem("Home").href("/")]),
            sidebar!(dual, label: "Two", items: [sideitem("Work").rows(["One", "Two"])]),
        ]
    });
    assert!(!html.contains("data-o="), "{}", bare(&html));
    let html = bare(&html);
    for part in ["data-close=\"true\"", "<details", "type=\"checkbox\"", "type=\"radio\"", "popover=\"auto\"", "href=\"/docs/install\""] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn everything_the_old_sidebar_took_still_works() {
    let html = page(|| {
        div![
            sidebar!(title: "Shop", label: "Shop links", edge, sticky, success, lg, class: "bg-stone-950 text-white", list_class: "gap-7", menu_class: "rounded-full", id: "shop",
                navlink!("Orders", "#orders", icon: icons::package(), badge: "3", active), navlink!("Returns", "#returns")),
            sidebar!(navgroup!("Archive", closed, title_class: "text-lg", navlink!("2025", "#2025")), navgroup!("Open", collapsible, icon: icons::settings(), navlink!("2026", "#2026"))),
        ]
    });
    let html = bare(&html);
    for part in ["id=\"shop\"", "aria-label=\"Shop links\"", "gap-7", "rounded-full", "bg-stone-950", "md:sticky", "border-l-2", "aria-current=\"page\"", "text-lg", "data-badge"] {
        assert!(html.contains(part), "{part}");
    }
    assert_eq!(html.matches("<details").count(), 4);
}

#[test]
fn text_is_text_and_bad_addresses_are_dropped() {
    let html = page(|| {
        div![sidebar!(brand: "<b>Hi</b>", home: "javascript:alert(1)", user: "<i>", user_href: "javascript:alert(2)", user_photo: "javascript:alert(3)",
            items: [sideitem("<script>").href("javascript:alert(4)"), sideitem("Good").href("/good").text("\"><img>"), sideitem("Out").href("https://otttter.dev").external()])]
    });
    assert!(!html.contains("javascript:") && !html.contains("<script>") && !html.contains("<b>Hi") && !html.contains("<img"));
    assert!(html.contains("href=\"/good\"") && html.contains("noopener noreferrer") && html.contains("aria-disabled=\"true\""));
}

#[test]
fn ids_stay_apart_and_names_cannot_break_the_style() {
    page(|| {
        div![
            sidebar!(items: ["One", "One", "-", "-"], last: ["One"]),
            sidebar!(items: ["One"], label: "Second"),
            sidebar!(dual, id: "a\"]}</style>", label: "Third", items: [sideitem("Work").rows(["One"])]),
        ]
    });
    let lab = Lab::new(&[], |p| p.items = Some(["One", "One", "One"].into()));
    assert_eq!((lab.at("One"), lab.at("One~2"), lab.at("One~3")), (0, 1, 2));
}

#[test]
fn the_address_opens_its_branch() {
    let mut lab = Lab::new(&[], |_| {});
    let (projects, web, settings) = (lab.at("Projects"), lab.at("Projects/Website"), lab.at("Settings"));
    assert!(!lab.kit.opened(&lab.mood, projects));
    lab.act(Deed::Wake("/projects/web/".into(), None), desk());
    assert_eq!(lab.kit.here(&lab.mood), Some(web));
    assert!(lab.kit.opened(&lab.mood, projects) && !lab.kit.opened(&lab.mood, settings));
    lab.act(Deed::Moved("/settings/billing/cards".into()), desk());
    assert_eq!(lab.kit.here(&lab.mood), Some(lab.at("Settings/Billing")));
    lab.act(Deed::Moved("/settingsx".into()), desk());
    assert_eq!(lab.kit.here(&lab.mood), None);
    let lab = Lab::new(&[], |p| p.current = Some("/projects/app".into()));
    assert_eq!(lab.kit.here(&lab.mood), Some(lab.at("Projects/App")));
}

#[test]
fn branches_fold_by_press_and_by_arrow() {
    let mut lab = Lab::new(&[], |_| {});
    let at = lab.at("Projects");
    lab.act(Deed::Fold(at), desk());
    assert!(lab.kit.opened(&lab.mood, at));
    lab.act(Deed::Key(at), press("ArrowRight"));
    assert!(lab.kit.opened(&lab.mood, at));
    lab.act(Deed::Key(at), press("ArrowLeft"));
    assert!(!lab.kit.opened(&lab.mood, at));
    let mut lab = Lab::new(&[], |p| p.lang = Some("ar".into()));
    lab.act(Deed::Key(at), press("ArrowLeft"));
    assert!(lab.kit.opened(&lab.mood, at));
    lab.act(Deed::Fold(999), desk());
    lab.act(Deed::Pick(999), desk());
    lab.act(Deed::Act(999, 9), desk());
    lab.act(Deed::Pin(999), desk());
    assert!(lab.heard().is_empty());
}

#[test]
fn a_small_sidebar_grows_when_a_branch_is_pressed() {
    let mut lab = Lab::new(&["mini"], |_| {});
    let at = lab.at("Projects");
    lab.act(Deed::Fold(at), desk());
    assert!(!lab.mini && lab.kit.opened(&lab.mood, at));
    assert_eq!(lab.heard(), ["small false"]);
    lab.act(Deed::Small, Poke { checked: true, ..desk() });
    assert!(lab.mini);
    lab.act(Deed::Small, Poke { checked: true, ..desk() });
    lab.act(Deed::Turn, desk());
    assert_eq!(lab.heard(), ["small true", "small false"]);
    let mut lab = Lab::new(&[], |_| {});
    lab.act(Deed::Turn, desk());
    assert!(!lab.mini && lab.heard().is_empty());
}

#[test]
fn picks_are_told_and_remembered() {
    let mut lab = Lab::new(&[], |p| p.recent = Some(2.into()));
    for key in ["Home", "Team/Ada", "Projects/App", "Team/Ada"] {
        lab.act(Deed::Pick(lab.at(key)), desk());
    }
    assert_eq!(lab.heard(), ["pick Home", "pick Ada", "pick App", "pick Ada"]);
    assert_eq!(lab.kit.recent(&lab.mood), [lab.at("Team/Ada"), lab.at("Projects/App")]);
    lab.act(Deed::Pick(lab.at("Team/Secret")), desk());
    assert!(lab.heard().is_empty());
    lab.act(Deed::Act(lab.at("Team/Board"), 0), desk());
    assert_eq!(lab.heard(), ["act Board Add a card"]);
    lab.act(Deed::Pick(lab.at("Team/Board")), desk());
    assert_eq!(lab.kit.current(&lab.mood), Some(lab.at("Team/Board")));
}

#[test]
fn a_pick_on_a_phone_closes_the_menu() {
    let mut lab = Lab::new(&["drawer"], |_| {});
    lab.act(Deed::Pick(lab.at("Home")), desk());
    assert_eq!(lab.mood.door, 0);
    lab.act(Deed::Pick(lab.at("Home")), phone());
    assert_eq!(lab.mood.door, 1);
    let out = lab.act(Deed::Escape, Poke { key: "Escape".into(), ..phone() });
    assert_eq!((lab.mood.door, out.focus.as_deref()), (2, Some("s-door")));
    assert!(lab.act(Deed::Escape, press("Escape")).focus.is_none());
}

#[test]
fn search_finds_names_paths_and_extra_words() {
    let mut lab = Lab::new(&["search"], |_| {});
    lab.act(Deed::Typed, typed("mobile"));
    assert_eq!(lab.kit.found("mobile"), [lab.at("Projects/App")]);
    assert_eq!(lab.mood.said, "1 found");
    assert_eq!(lab.kit.found("projects").len(), 2);
    assert_eq!(lab.kit.found("ad").first(), Some(&lab.at("Team/Ada")));
    lab.act(Deed::Typed, typed("projects"));
    lab.act(Deed::FindKey, press("ArrowUp"));
    assert_eq!(lab.mood.mark, 1);
    lab.act(Deed::FindKey, press("ArrowDown"));
    assert_eq!(lab.mood.mark, 0);
    let out = lab.act(Deed::FindKey, press("Enter"));
    assert_eq!(out.click, Some(lab.kit.row_id("f", lab.kit.found("projects")[0])));
    lab.act(Deed::FindKey, press("Escape"));
    assert!(lab.mood.typed.is_empty());
    lab.act(Deed::Typed, typed("zzzz"));
    assert_eq!(lab.mood.said, "Nothing found");
    assert!(lab.act(Deed::FindKey, press("Enter")).click.is_none());
    lab.act(Deed::FindKey, press("ArrowDown"));
    assert_eq!(lab.act(Deed::Wipe, desk()).focus.as_deref(), Some("s-find"));
    lab.act(Deed::Typed, typed(&"a".repeat(5000)));
    assert_eq!(lab.mood.typed.len(), 120);
}

#[test]
fn favourites_are_added_and_removed() {
    let mut lab = Lab::new(&["pins"], |p| p.pinned = Some(["Home", "Nobody"].into()));
    assert_eq!(lab.kit.pinned(&lab.mood), ["Home"]);
    lab.act(Deed::Pin(lab.at("Projects/App")), desk());
    lab.act(Deed::Pin(lab.at("Home")), desk());
    assert_eq!(lab.kit.pinned(&lab.mood), ["Projects/App"]);
    assert_eq!(lab.heard(), ["pins Home,App", "pins App"]);
}

#[test]
fn the_edge_is_pulled_within_its_bounds() {
    let mut lab = Lab::new(&["resize", "collapse"], |p| {
        p.width = Some(240.into());
        p.min = Some(200.into());
        p.max = Some(400.into());
    });
    lab.act(Deed::Grab, at(240.0));
    lab.act(Deed::Drag, at(300.0));
    assert_eq!(lab.kit.wide(&lab.mood), 300.0);
    lab.act(Deed::Drag, at(9000.0));
    assert_eq!(lab.kit.wide(&lab.mood), 400.0);
    lab.act(Deed::Drag, at(100.0));
    assert!(lab.mini);
    lab.act(Deed::Drag, at(260.0));
    assert!(!lab.mini);
    lab.act(Deed::Let, desk());
    assert!(lab.mood.pull.is_none());
    assert_eq!(lab.heard(), ["small true", "small false", "wide 260"]);
    lab.act(Deed::SizeKey, press("ArrowRight"));
    lab.act(Deed::SizeKey, Poke { shift: true, ..press("ArrowLeft") });
    assert_eq!(lab.kit.wide(&lab.mood), 228.0);
    lab.act(Deed::SizeKey, press("End"));
    assert_eq!(lab.kit.wide(&lab.mood), 400.0);
    lab.act(Deed::Usual, desk());
    assert_eq!(lab.kit.wide(&lab.mood), 240.0);
    let mut lab = Lab::new(&["resize", "right"], |p| p.width = Some(240.into()));
    lab.act(Deed::Grab, at(500.0));
    lab.act(Deed::Drag, at(460.0));
    assert_eq!(lab.kit.wide(&lab.mood), 280.0);
    lab.act(Deed::Drag, desk());
    assert!(lab.mood.pull.is_none());
}

#[test]
fn what_was_kept_comes_back_and_junk_does_not() {
    let kept = |lab: &mut Lab| {
        lab.act(Deed::Fold(lab.at("Projects")), desk());
        lab.act(Deed::Pin(lab.at("Team/Ada")), desk());
        lab.act(Deed::Pick(lab.at("Home")), desk());
        lab.act(Deed::Turn, desk()).keep
    };
    let make = || {
        Lab::new(&["collapse", "resize", "pins"], |p| {
            p.remember = Some("side".into());
            p.recent = Some(3.into());
        })
    };
    let (name, text) = kept(&mut make()).unwrap_or_default();
    assert_eq!(name, "side");
    let mut lab = make();
    let out = lab.act(Deed::Wake("/".into(), Some(text)), desk());
    assert!(lab.mini && out.keep.is_none());
    assert!(lab.kit.opened(&lab.mood, lab.at("Projects")));
    assert_eq!(lab.kit.pinned(&lab.mood), ["Team/Ada"]);
    assert_eq!(lab.kit.recent(&lab.mood), [lab.at("Home")]);
    assert!(lab.heard().is_empty());
    let mut lab = make();
    lab.act(Deed::Wake("/".into(), Some("wide=NaN\nfold=\nfold=é\nfold=+Nobody\npin=<b>\nlast=x\n===\nmini".into())), desk());
    assert!(!lab.mini && lab.mood.wide.is_none() && lab.mood.folds.is_empty() && lab.mood.recent.is_empty());
    lab.act(Deed::Wake("/".into(), Some("wide=99999".into())), desk());
    assert_eq!(lab.kit.wide(&lab.mood), 640.0);
    assert!(kept(&mut Lab::new(&["collapse"], |_| {})).is_none());
}

#[test]
fn a_workspace_is_switched() {
    let mut lab = Lab::new(&[], |p| p.spaces = Some([sideitem("Acme").id("a"), sideitem("Globex").id("g").href("/globex"), sideitem("Old").disabled(true)].into()));
    assert_eq!(lab.kit.space(&lab.mood), Some(0));
    let out = lab.act(Deed::Space(1), desk());
    assert_eq!((lab.kit.space(&lab.mood), out.click.as_deref()), (Some(1), Some("s-spaces-x")));
    lab.act(Deed::Space(2), desk());
    lab.act(Deed::Space(20), desk());
    assert_eq!(lab.kit.space(&lab.mood), Some(1));
    assert_eq!(lab.heard(), ["space g"]);
}

#[test]
fn the_panel_follows_the_page_until_a_tab_is_pressed() {
    let mut lab = Lab::new(&["dual"], |_| {});
    assert_eq!(lab.kit.tab(&lab.mood), Some(lab.at("Projects")));
    lab.act(Deed::Wake("/settings/billing".into(), None), desk());
    assert_eq!(lab.kit.tab(&lab.mood), Some(lab.at("Settings")));
    lab.act(Deed::Tab(lab.at("Team")), desk());
    assert_eq!(lab.kit.tab(&lab.mood), Some(lab.at("Team")));
    lab.act(Deed::Moved("/projects/app".into()), desk());
    assert_eq!(lab.kit.tab(&lab.mood), Some(lab.at("Projects")));
}

#[test]
fn it_speaks_fifteen_languages() {
    let all = [
        SideWord::Sidebar, SideWord::Menu, SideWord::Collapse, SideWord::Search, SideWord::Clear, SideWord::Nothing, SideWord::Found, SideWord::Favourites, SideWord::Recent, SideWord::Keep, SideWord::Drop, SideWord::More,
        SideWord::Less, SideWord::Resize, SideWord::New, SideWord::Outside, SideWord::Inside, SideWord::Spaces, SideWord::Account, SideWord::Sections,
    ];
    for lang in LANGS {
        for which in all {
            let said = word(Some(lang), which);
            assert!(!said.is_empty(), "{lang} {which:?}");
            assert_eq!(said.contains("{n}"), matches!(which, SideWord::Found | SideWord::More), "{lang} {which:?}");
            assert_eq!(said.contains("{name}"), matches!(which, SideWord::Keep | SideWord::Drop | SideWord::Inside), "{lang} {which:?}");
        }
    }
    assert_eq!(word(Some("de-AT"), SideWord::Menu), "Menü");
    assert_eq!(word(Some("xx"), SideWord::Menu), "Menu");
}

#[test]
fn the_live_forms_are_sound() {
    let html = page(|| {
        let small = state(false);
        div![
            sidebar!(collapsed: small, brand: "Acme", hotkey: "mod+b", items: [sideitem("Home").href("/").active(), sideitem("Work").open().rows([sideitem("One"), sideline(), sideitem("Two").rows(["Three"])])]),
            sidebar!(search, pins, resize, recent: 3, pinned: ["Home"], label: "All", items: rows().0, last: ["Help"], onpick: |_: String| {}, onaction: |_: String, _: String| {}, onspace: |_: String| {}, spaces: ["Acme"],
                user: "Ada", user_menu: [sideitem("Out").color("red")]),
            sidebar!(dual, search, label: "Two", items: rows().0, oncollapse: |_: bool| {}, onresize: |_: f64| {}, onpins: |_: Vec<String>| {}, collapse),
        ]
    });
    let html = bare(&html);
    for part in ["role=\"separator\"", "aria-valuenow=\"256\"", "aria-expanded=\"true\"", "aria-expanded=\"false\"", "type=\"search\"", "role=\"status\"", "aria-label=\"Add Ada to favourites\""] {
        assert!(html.contains(part), "{part}");
    }
}

#[test]
fn a_group_of_links_hides_what_is_over_the_limit() {
    let html = page(|| {
        div![
            navgroup!("Projects", limit: 1, badge: "3", action: btn!("Add", xs), navlink!("One", "/one"), navlink!("Two", "/two"), navlink!("Three", "/three")),
            navgroup!("Few", limit: 5, lang: "de", navlink!("Four", "/four")),
            navgroup!("Own", limit: 1, more: "All {n}", less: "Fewer", navlink!("Five", "/five"), navlink!("Six", "/six")),
        ]
    });
    assert!(html.contains("Show 2 more") && html.contains("Show less") && html.contains("All 1") && html.contains("Fewer"));
    assert_eq!(html.matches("<details").count(), 2);
}
