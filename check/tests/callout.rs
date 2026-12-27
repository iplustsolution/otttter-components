#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::Cell;
use std::rc::Rc;

use otttter::prelude::*;
use otttter_components::kit::alert::words::say;
use otttter_components::kit::alert::{bright, deep};
use otttter_components::kit::callout::draw::{lines, ticked};
use otttter_components::kit::callout::formula::{read, Piece};
use otttter_components::kit::callout::live::{address, load, save, Ask, Deed, Kit, Mood};
use otttter_components::kit::callout::{dusk, BARS,KIND_WORDS, LAYOUTS, SKINS};
use otttter_components::kit::color::math::Rgba;
use otttter_components::kit::many_css::{hex, hue};
use otttter_components::kit::sect::bell;
use otttter_components::kit::tick::Kid;
use otttter_components::*;
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const OWNER: &str = "my-0 mt-6 rounded-2xl border border-orange-400/25 bg-transparent bg-gradient-to-br from-orange-500/[0.12] to-amber-400/[0.04] px-5 py-4";

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    assert!(!page.contains(" style=\""));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count(), "{css}");
        assert_eq!(css.matches('(').count(), css.matches(')').count(), "{css}");
        for token in ["CALM", "MONO", "NOISE", "SERIF", "HAND", "INK", " OUT", " SPRING"] {
            assert!(!css.contains(token), "{token} was not replaced");
        }
    }
    page
}

fn seen(code: &str) -> Rgba {
    Rgba::from_hex(code).unwrap()
}

fn mixed(one: Rgba, share: f64, two: Rgba) -> Rgba {
    let (a, b) = (one.oklab(), two.oklab());
    let part = |one: f64, two: f64| one * share + two * (1.0 - share);
    let (l, x, y) = (part(a.0, b.0), part(a.1, b.1), part(a.2, b.2));
    Rgba::from_oklch(l, x.hypot(y), y.atan2(x).to_degrees())
}

#[test]
fn every_color_can_be_read_on_every_surface() {
    let mut weak: Vec<String> = Vec::new();
    let mut check = |what: String, found: f64, want: f64| {
        if found < want {
            weak.push(format!("{what}: {found:.2}"));
        }
    };
    for color in Color::ALL {
        let tone = seen(hex(hue(color)));
        let (_, chroma, turn) = tone.oklch();
        let day = |ground: Rgba| (ground, "#1c1917", "#44403c", 0.68);
        let low = |ground: Rgba| (ground, "#1c1917", "#44403c", 0.63);
        let night = |ground: Rgba| (ground, "#fafaf9", "#d6d3d1", 0.62);
        let snow = |ground: Rgba| (ground, "#ffffff", "#e6e9ee", 0.46);
        let note = |ground: Rgba| (ground, "#1c1917", "#44403c", 0.58);
        let (white, page, dark, black) = (seen("#ffffff"), seen("#fafaf9"), seen("#1c1917"), seen("#0c0a09"));
        let late = dusk(hue(color)).split_once('#').map_or(tone, |(_, code)| seen(&format!("#{}", &code[..6])));
        for (name, (ground, ink, body, share)) in [
            ("page", day(page)),
            ("tint", day(page.mix(tone, 0.07))),
            ("gradient", day(page.mix(tone, 0.119))),
            ("clay", low(mixed(tone, 0.14, white))),
            ("crystal", low(mixed(tone, 0.22, white))),
            ("aurora", low(white.mix(tone, 0.2))),
            ("night page", night(black)),
            ("night tint", night(dark.mix(late, 0.12))),
            ("night gradient", night(dark.mix(late, 0.204))),
            ("night clay", night(mixed(late, 0.14, dark))),
            ("night crystal", night(mixed(late, 0.22, dark))),
            ("night aurora", night(dark.mix(late, 0.2))),
            ("blueprint", snow(mixed(tone, 0.34, seen("#0a1f44")))),
            ("chalk", snow(seen("#2c3d36"))),
            ("terminal", (seen("#0c0f0d"), "#fafaf9", "#b8b2ac", 0.58)),
            ("neon", (mixed(tone, 0.3, seen("#0b0a10")), "#fafaf9", "#b8b2ac", 0.58)),
            ("paper", (seen("#fffdf5"), "#1c1917", "#57534e", 0.66)),
            ("sticky", note(Rgba::from_oklch(0.905, chroma * 0.74, turn))),
            ("old sticky", note(mixed(tone, 0.34, white))),
            ("steel", (seen("#c9ccd1"), "#1c1917", "#44403c", 0.46)),
            ("dark steel", (seen("#3f4247"), "#fafaf9", "#c7c9cc", 0.38)),
        ] {
            let tone = if name.starts_with("night") { late } else { tone };
            let title = mixed(tone, share, seen(ink));
            check(format!("{name} title {color:?}"), title.contrast(ground), 4.5);
            check(format!("{name} text {color:?}"), seen(body).contrast(ground), 4.5);
            check(format!("{name} chip {color:?}"), mixed(tone, share - 0.09, seen(ink)).contrast(ground.mix(tone, 0.16)), 4.5);
        }
        let class = deep(hue(color));
        let filled = seen(&class[class.find('#').unwrap()..][..7]);
        let (ink, dim) = if bright(color) { ("#1c1917", 0.16) } else { ("#ffffff", 0.08) };
        check(format!("solid {color:?}"), seen(ink).contrast(filled), 4.5);
        check(format!("solid text {color:?}"), seen(ink).mix(filled, dim).contrast(filled), 4.5);
        check(format!("solid chip {color:?}"), seen(ink).contrast(filled.mix(tone, 0.16)), 4.5);
    }
    assert!(weak.is_empty(), "{}", weak.join("\n"));
}

#[test]
fn a_plain_callout_is_light() {
    let html = page(|| callout!("Note", text: "Pages run on the server first."));
    assert!(!html.contains("<style>") && !html.contains("data-") && !html.contains("ot-as"), "{html}");
    assert!(html.contains("role=\"note\"") && html.contains("Pages run on the server first."));
    assert!(html.len() < 1_600 && !html.contains("_code]"), "{}", html.len());
    assert!(page(|| callout!("Note", text: "Use `send`.")).contains("_code]") && page(|| callout!("Note", p!["Own"])).contains("_a]"));
    for view in [callout!("A", success, outline), callout!("A", solid), callout!("A", tip), callout!("A", lg, gradient), callout!(warning, text: "b"), callout!("A", raised, icon: "x")] {
        assert!(!view.to_string().contains("<style>"));
    }
}

#[test]
fn everything_the_old_callout_did_still_works() {
    let html = page(|| callout!("Careful", warning, text: "One", class: "mt-9 px-9", title_class: "uppercase", text_class: "italic", icon_class: "text-red-500", id: "here", "data-test": "yes", p!["Two ", code!["three"]]));
    for part in ["mt-9", "px-9", "uppercase", "italic", "text-red-500", "id=\"here\"", "data-test=\"yes\"", "Careful", "One", "<code>three</code>", "my-4", "<svg"] {
        assert!(html.contains(part), "{part} is missing in {html}");
    }
    let bare = page(|| callout!(text: "No title and no icon, just a note.", plain));
    assert!(!bare.contains("<svg") && bare.contains("just a note"));
    let untitled = page(|| callout!(warning, text: "Only a color."));
    assert!(!untitled.contains(">Warning<") && untitled.contains("<svg"));
    let emoji = page(|| callout!("Idea", icon: "💡"));
    assert!(emoji.contains('💡') && !emoji.contains("<svg"));
    let own = page(|| callout!("Loud", "role": "status"));
    assert_eq!((own.matches("role=").count(), own.contains("role=\"status\"")), (1, true), "{own}");
    let name = String::from("Set later");
    assert!(callout!(title: name.clone(), text: "maybe").to_string().contains("Set later"));
    assert!(callout!(p!["Only children"]).to_string().contains("Only children"));
    for (view, class) in [(callout!("A", xs), "text-xs"), (callout!("A", xl), "text-lg"), (callout!("A", square), "rounded-none"), (callout!("A", pill), "rounded-[1.75rem]")] {
        assert!(view.to_string().contains(class), "{class}");
    }
}

#[test]
fn a_box_with_its_own_border_gets_no_bar() {
    let html = callout!(primary, plain, p!["Rich text"], class: OWNER, text_class: "text-sm").to_string();
    assert!(!html.contains("before:") && html.contains("bg-gradient-to-br") && html.contains("px-5") && html.contains("mt-6"));
    assert!(!html.contains("color-mix(in_oklab,var(--al-h)_var(--as-w),transparent)"), "{html}");
    assert!(callout!("A").to_string().contains("before:"));
    assert!(!callout!("A", bar: "none").to_string().contains("data-as-bar"));
}

#[test]
fn kinds_bring_their_name_icon_and_color() {
    for word in KIND_WORDS {
        assert_eq!(kit::Callout::<Node> { kind: Some(word.into()), ..Default::default() }.own_kind().map(|kind| kind.name), Some(word));
        assert!(!say(Some("ja"), word).is_empty());
    }
    let html = page(|| callout!(tip, text: "One"));
    assert!(html.contains(">Tip<") && html.contains("#059669"));
    assert!(page(|| callout!(deprecated, lang: "de")).contains(say(Some("de"), "deprecated")));
    assert!(page(|| callout!(kind: "hint")).contains(">Tip<"));
    assert!(!page(|| callout!(kind: "nonsense", text: "x")).contains("nonsense"));
    assert!(page(|| callout!(tip, violet)).contains("#7c3aed"));
    let named = page(|| callout!("Members only", important, named));
    assert!(named.contains(">Important<") && named.contains(">Members only<"));
    assert!(page(|| callout!("Read this", warning, tab)).contains("Warning</p>"));
    assert!(page(|| callout!("Read this", tab, name: "Heads up")).contains("Heads up</p>"));
    let quote = page(|| callout!(quote, text: "Said", by: "Mia Sol", role: "Baker"));
    assert!(!quote.contains(">Quote<") && quote.contains(">MS<") && quote.contains("Baker"));
    let right = page(|| callout!(tip, lang: "ar", fold));
    assert!(right.contains("dir=\"rtl\"") && right.contains("lang=\"ar\""));
}

#[test]
fn every_layout_and_skin_brings_its_own_rules() {
    for (views, names, key) in [
        (vec![callout!("A", card), callout!("A", tab), callout!("A", corner), callout!("A", big), callout!("A", spot), callout!("A", margin)], &LAYOUTS[..], "data-as"),
        (
            vec![
                callout!("A", paper), callout!("A", tape), callout!("A", sticky), callout!("A", terminal), callout!("A", blueprint), callout!("A", chalk), callout!("A", handwritten),
                callout!("A", neon), callout!("A", aurora), callout!("A", crystal), callout!("A", holo), callout!("A", clay), callout!("A", metal),
            ],
            &SKINS[..],
            "data-as-skin",
        ),
        (
            vec![callout!("A", bar: "solid"), callout!("A", bar: "gradient"), callout!("A", bar: "dashed"), callout!("A", bar: "dotted"), callout!("A", bar: "double")],
            &BARS[..5],
            "data-as-bar",
        ),
    ] {
        for (view, name) in views.into_iter().zip(names) {
            let html = view.to_string();
            assert!(html.contains(&format!("{key}=\"{name}\"")), "{name}: {html}");
            let known = ["card", "tab", "corner", "big", "solid"].contains(name) || html.contains(&format!("[{key}={name}]"));
            assert!(known, "{name} has no rule");
            for other in SKINS.iter().filter(|other| *other != name) {
                assert!(!html.contains(&format!("[data-as-skin={other}]")), "{name} ships {other}");
            }
        }
    }
    page(|| callout!("All", card, neon, solid, spot, drawn, bar: "gradient", lang: "fr", text: "x"));
}

#[test]
fn every_part_is_drawn_and_can_be_checked() {
    let html = page(|| {
        callout!("Everything", violet, card, badge: "Beta", since: "2.0", stamp: "4 min", level: 3, anchor: "all", text: "Text",
            points: ["Point `one`"], steps: ["Step **two**"], checks: ["[x] Done", "[ ] Open"], code: "let a = 1;", code_lang: "rust",
            dos: ["Yes"], donts: ["No"], compare: [("Left", "One"), ("Right", "Two")], formula: "a // b",
            image: "/a.avif", alt: "A", caption: "Cap", media: div!["Own media"], by: "Ida Holm", role: "Editor",
            link: "#more", more: "More", see: [("Next", "#next")], see_title: "Go on", footer: span!["Foot"], helpful, back: "#up",
            p!["Child"])
    });
    for part in [
        "Beta", "Since 2.0", "4 min", "<h3", "id=\"all\"", "href=\"#all\"", "<code>one</code>", "<strong>two</strong>", "type=\"checkbox\"", "/2", "ot-ik-", ">Do<", ">Don’t<", "<dt>Left</dt>",
        "role=\"math\"", "alt=\"A\"", "Cap", "Own media", ">IH<", "Editor", "href=\"#more\"", "Go on", "href=\"#next\"", "Foot", "Was this helpful?", "href=\"#up\"", "Child",
    ] {
        assert!(html.contains(part), "{part} is missing in {html}");
    }
    assert_eq!(html.matches(" checked").count(), 1);
    assert!(!html.contains("<button"));
    let term = page(|| callout!(term: "Bloom", spoken: "/bluːm/", text: "Water"));
    assert!(term.contains("<dfn>Bloom</dfn>") && term.contains(">Definition<") && term.contains("/bluːm/"));
    let folded = page(|| callout!("Answer", closed, level: 4, text: "42"));
    assert!(folded.contains("<details") && !folded.contains(" open") && folded.contains("<h4"));
    assert!(page(|| callout!("Answer", fold, text: "42")).contains(" open"));
    let numbered = page(|| div![callout!("A", numbered), callout!("B", number: "†"), callout!(numbered, text: "C")]);
    assert_eq!((numbered.matches("data-as-counted=").count(), numbered.matches("data-as-count=").count()), (2, 2));
    let nested = page(|| callout!("Out", card, callout!("In", tip, text: "Deep"), callout!("In too", warning, paper)));
    assert_eq!(nested.matches("role=\"note\"").count(), 3);
    let odd = page(|| callout!("", text: "", points: Vec::<String>::new(), badge: ""));
    assert!(!odd.contains("class=\"ot-as-line\"") && !odd.contains("<ul"), "{odd}");
    let versions = page(|| callout!(text: "No title", since: "5.0"));
    assert!(versions.contains("Since 5.0") && versions.matches("<svg").count() == 1);
    let label = page(|| callout!(tip, named, text: "Only the name"));
    assert_eq!((label.matches("Tip</p>").count(), label.matches("<svg").count()), (1, 1), "{label}");
    assert_eq!(page(|| callout!(tab, tip, text: "x")).matches("<svg").count(), 1);
}

#[test]
fn own_colors_and_parts_take_classes() {
    let html = page(|| callout!("Own", tint: "#0f766e", text: "x"));
    assert!(html.contains("data-al-tint=\"0f766e\"") || html.contains("data-al-tint=\""));
    assert!(html.contains("--al-lh:#") && html.contains("--al-dh:#"));
    assert!(page(|| callout!("Own", color: "#0f766e")).contains("--al-lh:#"));
    assert!(!page(|| callout!("Own", tint: "nothing")).contains("--al-lh:#"));
    let classes = page(|| {
        callout!("A", badge: "B", head_class: "k-head", body_class: "k-body", badge_class: "k-badge", name_class: "k-name", named, code: "x", code_class: "k-code", image: "/a", media_class: "k-media",
            link: "#", link_class: "k-link", footer: span!["f"], footer_class: "k-foot")
    });
    for class in ["k-head", "k-body", "k-badge", "k-name", "k-code", "k-media", "k-link", "k-foot"] {
        assert!(classes.contains(class), "{class}");
    }
}

#[test]
fn parts_on_solid_use_the_ink_and_not_the_color() {
    let deep = page(|| callout!("A", violet, solid, badge: "New"));
    let bright = page(|| callout!("A", amber, solid, badge: "New"));
    assert!(deep.contains("data-as-full=\"deep\"") && bright.contains("data-as-full=\"bright\""));
    assert!(deep.contains("{--as-h:#000;") && !page(|| callout!("A", violet, badge: "New")).contains("{--as-h:#000;"));
    for other in [page(|| callout!("A", solid, paper)), page(|| callout!("A", solid, text: "x")), page(|| callout!("A", solid, margin))] {
        assert!(!other.contains("data-as-full=\""), "{other}");
    }
}

#[test]
fn languages_run_their_own_way() {
    assert!(page(|| callout!(tip, lang: "ar", text: "x")).contains("dir=\"rtl\""));
    assert!(page(|| callout!("שלום", lang: "he")).contains("dir=\"rtl\""));
    assert!(!page(|| callout!(tip, lang: "de", text: "x")).contains("dir="));
}

#[test]
fn copy_and_votes_have_real_buttons() {
    let copy = page(|| callout!("Run", copy, code: "cargo run", anchor: "run"));
    assert!(copy.contains("ot-as-copy") && copy.contains("Copy link") && copy.matches("<button").count() == 2, "{copy}");
    let link = page(|| callout!("Run", code: "cargo run", anchor: "run"));
    assert!(!link.contains("<button") && link.contains("href=\"#run\""));
    let two = page(|| div![callout!("A", helpful), callout!("B", helpful, vote: "Clear?", thanks: "Noted")]);
    let names: Vec<&str> = two.split(" name=\"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    assert_eq!(names.len(), 4);
    assert!(names[0] == names[1] && names[2] == names[3] && names[0] != names[2], "{names:?}");
    assert!(two.contains("Clear?") && two.contains("Noted"));
    let heard = page(|| callout!("A", onvote: |_good: bool| {}, checks: ["x"], oncheck: |_: (usize, bool)| {}));
    assert!(heard.contains("Was this helpful?"));
    page(|| callout!("Keep", remember: "keep-1", checks: ["x", "[x] y"], helpful));
}

fn said(text: &str) -> String {
    fn read(kids: &[Kid<Node>], out: &mut String) {
        for kid in kids {
            match kid {
                Kid::Text(text) => out.push_str(text),
                Kid::Part(part) => {
                    out.push_str(&format!("<{}{}>", part.tag, part.attrs.iter().map(|(name, value)| format!(" {name}={value}")).collect::<String>()));
                    read(&part.kids, out);
                    out.push_str("</>");
                }
                Kid::Draw(_) | Kid::Own(_) => out.push('?'),
            }
        }
    }
    let mut out = String::new();
    read(&lines(text.to_string()), &mut out);
    out
}

#[test]
fn text_reads_code_bold_and_links() {
    assert_eq!(said("Use `send` **now**, [here](/docs)."), "Use <code>send</> <strong>now</>, <a href=/docs>here</>.");
    assert_eq!(said("2 * 3 * 4 and a_b_c"), "2 * 3 * 4 and a_b_c");
    assert_eq!(said("<b>not html</b>"), "<b>not html</b>");
    assert!(!said("[no](javascript:alert(1))").contains("href"));
    assert_eq!((ticked("[x] a"), ticked("[X]b"), ticked(" [ ] c"), ticked("d")), ((true, "a"), (true, "b"), (false, "c"), (false, "d")));
}

#[test]
fn formulas_are_read_like_people_write_them() {
    let word = |text: &str| Piece::Letter(text.into());
    let plain = |text: &str| Piece::Plain(text.into());
    assert_eq!(read("x^2"), [word("x"), Piece::Up(vec![plain("2")])]);
    assert_eq!(read("water // coffee"), [Piece::Over(vec![word("water")], vec![word("coffee")])]);
    assert_eq!(read("(a+b)//c"), [Piece::Over(vec![word("a"), plain("+"), word("b")], vec![word("c")])]);
    assert_eq!(read("f(x)//2"), [Piece::Over(vec![word("f"), Piece::Fence(vec![word("x")])], vec![plain("2")])]);
    assert_eq!(read("sqrt{x}"), [Piece::Root(vec![word("x")])]);
    assert_eq!(read("a_1^2"), [word("a"), Piece::Low(vec![plain("1")]), Piece::Up(vec![plain("2")])]);
    assert_eq!(read("pi <= 4*r"), [plain("π"), plain(" "), plain("≤"), plain(" "), plain("4"), plain("·"), word("r")]);
    for broken in ["", "^", "//", "a//", "{{{", "}}}", "((", "))", "sqrt{", "a^^^b", "_", "{a}//{b", &"(".repeat(400), &"^".repeat(400), &"{".repeat(4_000)] {
        read(broken);
    }
    page(|| callout!("Long", formula: "e^{i*pi} + 1 = 0 and (1 // 2)^{t // T} != sqrt{a^2 + b^2} // sin(x)"));
}

#[test]
fn ticks_and_votes_are_kept() {
    assert_eq!((save(&[0, 2], Some(true)), save(&[], None)), ("0,2|yes".into(), "|".into()));
    assert_eq!((load("0,2|yes"), load("|no"), load(""), load("x,3")), ((vec![0, 2], Some(true)), (vec![], Some(false)), (vec![], None), (vec![3], None)));
    let (ticks, votes) = (Rc::new(Cell::new((9, false))), Rc::new(Cell::new(0)));
    let (one, two) = (ticks.clone(), votes.clone());
    let kit = Kit {
        remember: Some("list".into()),
        ticked: vec![1],
        code: Some("cargo".into()),
        anchor: Some("here".into()),
        oncheck: Some(bell(move |(at, on): (usize, bool)| one.set((at, on)))),
        onvote: Some(bell(move |good: bool| two.set(if good { 1 } else { -1 }))),
    };
    let mut mood = Mood::default();
    assert_eq!(kit.ticks(&mood), [1]);
    assert_eq!(kit.act(&mut mood, &Deed::Tick(0), true).asks, [Ask::Keep("list".into(), "0,1|".into())]);
    assert_eq!((ticks.get(), kit.ticks(&mood).to_vec()), ((0, true), vec![0, 1]));
    kit.act(&mut mood, &Deed::Tick(1), false);
    assert_eq!(kit.act(&mut mood, &Deed::Vote(false), true).asks, [Ask::Keep("list".into(), "0|no".into())]);
    assert_eq!((votes.get(), mood.vote), (-1, Some(false)));
    let mut later = Mood::default();
    kit.act(&mut later, &Deed::Wake(Some("0|no".into())), false);
    assert_eq!((later.ticks.clone(), later.vote, later.live), (Some(vec![0]), Some(false), true));
    assert_eq!(kit.act(&mut later, &Deed::Copy("code"), false).asks, [Ask::Copy("code", "cargo".into())]);
    let done = kit.act(&mut later, &Deed::Copied("code", true), false);
    assert_eq!(later.said.map(|(name, good, _)| (name, good)), Some(("code", true)));
    let (wait, hush) = done.later.unwrap();
    assert!(wait >= 1_500);
    kit.act(&mut later, &Deed::Copied("link", false), false);
    kit.act(&mut later, &hush, false);
    assert!(later.said.is_some(), "an old timer must not end a newer message");
    assert_eq!(address("https://a.example/b?c=1#old", "new"), "https://a.example/b?c=1#new");
}
