#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::area::{aim, change, landing, linked, measure, read, safe, share, stepped, tidied, work, Aim, Desk, Kind, Mind};
use otttter_components::*;

struct Live {
    scope: otttter_reactivity::Scope,
    view: fn() -> Node,
}

impl Live {
    fn new(view: fn() -> Node) -> Live {
        Live { scope: otttter_reactivity::Scope::new(), view }
    }

    fn draw(&self) -> String {
        for _ in 0..4 {
            self.scope.render(self.view);
            self.scope.run_effects();
        }
        self.scope.render(self.view).to_string()
    }

    fn fire(&self, name: &str, wanted: &str, event: Event) -> String {
        let node = self.scope.render(self.view);
        handler(&node, name, wanted).expect("a handler").call(event);
        self.draw()
    }

    fn typed(&self, text: &str) -> String {
        self.fire("input", "<textarea", Event { value: text.into(), ..Event::default() })
    }

    fn key(&self, key: &str) -> String {
        self.fire("keydown", "<textarea", Event { key: key.into(), ..Event::default() })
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

fn html(view: fn() -> Node) -> String {
    Live::new(view).draw()
}

fn value(page: &str) -> String {
    let start = page.split("<textarea").nth(1).unwrap_or_default();
    start.split_once('>').map(|(_, rest)| rest.split("</textarea>").next().unwrap_or_default().to_string()).unwrap_or_default()
}

fn at(caret: usize) -> Mind {
    Mind { caret: Some(caret), open: true, fresh: true, ..Mind::default() }
}

fn picked(words: &str) -> Mind {
    Mind { picked: words.into(), lost: true, ..Mind::default() }
}

fn desk(mut props: kit::Textbox<()>) -> Desk {
    props.desk()
}

#[test]
fn a_plain_textarea_stays_light() {
    for view in [(|| textbox!("Message")) as fn() -> Node, || textbox!("Bio", max: 280, hint: "Hi", rows: 2, grow, pill, violet), || textbox!(placeholder: "Small", sm, underline, most: 6)] {
        let page = html(view);
        for extra in ["ot-ta-well", "ot-ta-list", "data-entry", "ot-e "] {
            assert!(!page.contains(extra), "{extra} in {page}");
        }
    }
}

#[test]
fn the_old_settings_still_work() {
    let page = html(|| textbox!("Bio", value: "Hello", max: 9, rows: 3, required, name: "bio", hint: "Short", box_class: "bg-red-50", input_class: "font-mono", label_class: "text-red-900"));
    for part in ["5/9", "rows=\"3\"", "maxlength=\"9\"", "name=\"bio\"", "Short", "bg-red-50", "font-mono", "text-red-900", "Hello</textarea>", "Drag to resize"] {
        assert!(page.contains(part), "{part} in {page}");
    }
    assert!(!html(|| textbox!("A", grow)).contains("Drag to resize"));
    assert!(!html(|| textbox!("A", fixed)).contains("Drag to resize"));
    assert!(html(|| textbox!("A", error: "Too short")).contains("role=\"alert\""));
}

#[test]
fn a_change_is_found_and_gives_the_caret() {
    assert_eq!(change("hello", "hello!"), 5..6);
    assert_eq!(change("héllo", "hé llo"), 3..4);
    assert_eq!(change("one two", "one"), 3..3);
    assert_eq!(change("", "abc"), 0..3);
    assert_eq!(change("aaa", "aaaa").end, 4);
    assert_eq!(change("👩‍💻", "👩‍💻x").end, "👩‍💻x".len());
    assert_eq!(stepped("ab", Some(1), "ArrowLeft"), Some(0));
    assert_eq!(stepped("ab", Some(2), "ArrowRight"), Some(2));
    assert_eq!(stepped("é", Some(2), "ArrowLeft"), None);
}

#[test]
fn a_tool_never_guesses_where_to_work() {
    let text = "the cat and the dog";
    assert_eq!(aim(text, &picked("cat")), Aim::At(4, 7));
    assert_eq!(aim(text, &picked("the")), Aim::Twice);
    assert_eq!(aim(text, &Mind { lost: true, ..Mind::default() }), Aim::Lost);
    for name in ["bold", "italic", "strike", "code"] {
        assert!(work(name, text, Aim::Twice, "  ").is_err());
        assert!(work(name, text, Aim::Lost, "  ").is_err());
        assert!(work(name, "word ", Aim::At(5, 5), "  ").is_err());
    }
    assert!(work("list", "a\nb", Aim::Lost, "  ").is_err());
    assert_eq!(work("list", "only line", Aim::Lost, "  ").as_deref(), Ok("- only line"));
}

#[test]
fn tools_turn_on_and_off() {
    let on = |name: &str, text: &str, from, to| work(name, text, Aim::At(from, to), "  ").unwrap();
    assert_eq!(on("bold", "a cat sat", 2, 5), "a **cat** sat");
    assert_eq!(on("bold", "a **cat** sat", 4, 7), "a cat sat");
    assert_eq!(on("bold", "a **cat** sat", 2, 9), "a cat sat");
    assert_eq!(on("bold", "a cat sat", 4, 4), "a **cat** sat");
    assert_eq!(on("bold", "a cat sat", 1, 6), "a **cat** sat");
    assert_eq!(on("italic", "a **cat** sat", 4, 7), "a ***cat*** sat");
    assert_eq!(on("italic", "a ***cat*** sat", 5, 8), "a **cat** sat");
    assert_eq!(on("bold", "one\n\ntwo", 0, 8), "**one**\n\n**two**");
    assert_eq!(on("code", "one\ntwo", 0, 7), "```\none\ntwo\n```");
    assert_eq!(on("heading", "Hi", 2, 2), "# Hi");
    assert_eq!(on("heading", "# Hi", 2, 2), "## Hi");
    assert_eq!(on("heading", "### Hi", 2, 2), "Hi");
    assert_eq!(on("list", "a\nb", 0, 3), "- a\n- b");
    assert_eq!(on("list", "- a\n- b", 0, 7), "a\nb");
    assert_eq!(on("numbers", "- a\n- b", 0, 7), "1. a\n2. b");
    assert_eq!(on("tasks", "a", 1, 1), "- [ ] a");
    assert_eq!(on("quote", "x\ny", 2, 2), "x\n> y");
    assert_eq!(on("indent", "a\nb", 0, 3), "  a\n  b");
    assert_eq!(on("outdent", "  a\n b", 0, 6), "a\nb");
    assert_eq!(landing("a cat sat", "a **cat** sat", Aim::At(2, 5)), Some(9));
    for (name, _) in kit::area::TOOLS {
        for text in ["", "é", "日本語\n👩‍💻", "- \n", "**"] {
            for from in (0..=text.len()).filter(|at| text.is_char_boundary(*at)) {
                let new = work(name, text, Aim::At(from, text.len()), "\t").unwrap_or_default();
                assert!(new.is_empty() || new.chars().count() + 6 > text.chars().count());
            }
        }
    }
}

#[test]
fn links_are_safe() {
    assert_eq!(linked("see docs", Aim::At(4, 8), "example.com").as_deref(), Ok("see [docs](https://example.com)"));
    assert_eq!(linked("", Aim::At(0, 0), "https://a.co/x").as_deref(), Ok("[a.co/x](https://a.co/x)"));
    assert!(linked("x", Aim::At(0, 1), "javascript:alert(1)").is_err());
    assert!(linked("x", Aim::At(0, 1), "").is_err());
    assert!(linked("x x", Aim::Twice, "a.co").is_err());
    for bad in ["javascript:alert(1)", "JaVaScRiPt:x", "data:text/html,x", "//evil.example", "/\\evil.example", "vbscript:x", " https://a b"] {
        assert_eq!(safe(bad), None, "{bad}");
    }
    assert!(safe("mailto:ada@example.com").is_some() && safe("/docs").is_some() && safe("#top").is_some());
}

#[test]
fn enter_carries_lists_and_code_on() {
    let lists = desk(kit::Textbox { look: { let mut look = Look::default(); look.words.push("markdown"); look }, ..Default::default() });
    let go = |old: &str| lists.enters(old, &format!("{old}\n")).map(|(text, _)| text);
    assert_eq!(go("- a").as_deref(), Some("- a\n- "));
    assert_eq!(go("9. a").as_deref(), Some("9. a\n10. "));
    assert_eq!(go("  - [x] a").as_deref(), Some("  - [x] a\n  - [ ] "));
    assert_eq!(go("- a\n- ").as_deref(), Some("- a\n"));
    assert_eq!(go("plain"), None);
    assert_eq!(lists.enters("- a", "- ab"), None);
    let code = desk(kit::Textbox { look: { let mut look = Look::default(); look.words.push("code"); look }, tab: Some(2.into()), ..Default::default() });
    assert_eq!(code.enters("  if x {", "  if x {\n").map(|(text, _)| text).as_deref(), Some("  if x {\n    "));
}

#[test]
fn text_is_tidied_and_measured() {
    assert_eq!(tidied("trim", "  a   b \n\n\n c  \n"), "a b\n\nc");
    assert_eq!(tidied("sort", "b\nA\n\nc"), "A\nb\nc");
    assert_eq!(tidied("same", "a\nb\na"), "a\nb");
    assert_eq!(tidied("blank", "a\n\nb"), "a\nb");
    assert_eq!(tidied("sentence", "HELLO there. how ARE you"), "Hello there. How are you");
    assert_eq!(tidied("title", "the big-red dog's day"), "The Big-Red Dog's Day");
    assert_eq!(measure("words", "One, two - three."), 3);
    assert_eq!(measure("lines", "a\nb\n"), 3);
    assert_eq!(measure("sentences", "Hi. You? Yes!"), 3);
    assert_eq!(share(Some("64%")), (Some(64.0), ""));
    assert_eq!(share(Some("failed")), (None, "failed"));
}

#[test]
fn markdown_becomes_blocks_and_never_html() {
    let blocks = read("# Hi\nplain **bold *both*** `x` ~~no~~\nmore\n\n- [x] done\n  1. deep\n> said\n---\n```\n<b>\n```");
    let kinds: Vec<&Kind> = blocks.iter().map(|block| &block.kind).collect();
    assert!(matches!(kinds[0], Kind::Head(1)) && matches!(kinds[1], Kind::Para));
    assert!(matches!(kinds[2], Kind::Item { done: Some(true), .. }) && matches!(kinds[3], Kind::Item { deep: 1, .. }));
    assert!(matches!(kinds[4], Kind::Cite) && matches!(kinds[5], Kind::Rule) && matches!(kinds[6], Kind::Code));
    assert!(blocks[1].inks.iter().any(|ink| ink.text == "bold " && ink.bold && !ink.italic));
    for odd in ["**", "*", "`", "[", "[a](", "[a]()", "\\", "a_b_c", "[[x](y)", "~~", "***a", "1.", "```", "é*é*", "[é](é)"] {
        read(odd);
    }
    let page = html(|| textbox!("A", preview, view: "preview", value: "<img src=x onerror=alert(1)> [x](javascript:alert(1)) [ok](https://a.co)"));
    assert!(!page.contains("<img") && !page.contains("href=\"javascript"));
    assert!(page.contains("href=\"https://a.co\"") && page.contains("noopener"));
}

#[test]
fn the_mirror_holds_the_same_text() {
    let mut props = kit::Textbox::<()> { max: Some(6.into()), warn_at: Some(3.into()), mentions: Some(["Ada"].into()), ..Default::default() };
    props.look.words.push("soft_max");
    let desk = props.desk();
    for text in ["", "abc", "abcdefgh", "@Ada hi", "日本語日本語日本語", "a\n\nb"] {
        for caret in 0..=text.len() {
            let lines = desk.lines(text, &at(caret));
            let whole: String = lines.iter().flat_map(|line| line.pieces.iter().map(|piece| piece.text.as_str())).collect();
            assert_eq!(whole, text);
        }
    }
    let marks: Vec<&str> = desk.lines("abcdefgh", &Mind::default())[0].pieces.iter().map(|piece| piece.mark).collect();
    assert_eq!(marks, ["", "ot-ta-warn", "ot-ta-over"]);
}

#[test]
fn a_list_opens_picks_and_closes() {
    let live = Live::new(|| textbox!("Note", mentions: [("🎨", "Grace", "Design"), ("👩‍💻", "Ada", "Code")], templates: [("Thanks", "Thank you so much")], empty: "Nobody"));
    let page = live.typed("hi @gr");
    assert!(page.contains("role=\"listbox\"") && page.contains("ace</span>") && page.contains("Design") && !page.contains("Code"), "{page}");
    assert!(live.key("Escape").contains("aria-expanded=\"false\""));
    assert!(live.typed("hi @zz").contains("Nobody"));
    live.typed("hi @gr");
    assert_eq!(value(&live.key("Enter")), "hi @Grace ");
    live.typed("hi @Grace \n");
    live.typed("/tha");
    assert_eq!(value(&live.key("Enter")), "Thank you so much");
    let page = live.typed("a /tha");
    let tag = page.split("<textarea").nth(1).and_then(|rest| rest.split('>').next()).unwrap_or_default();
    assert!(value(&page) == "a /tha" && tag.contains("aria-expanded=\"false\""), "{tag}");
}

#[test]
fn enter_sends_and_shift_enter_does_not() {
    fn view() -> Node {
        let sent = state(String::new());
        let text = state(String::new());
        div![textbox!("Ask", bind: text, prompt, empties, enter: move |words| sent.set(words)), p![id: "sent", "sent:", sent]]
    }
    let live = Live::new(view);
    live.typed("hello");
    let page = live.fire("keydown", "<textarea", Event { key: "Enter".into(), shift: true, ..Event::default() });
    assert!(page.contains("sent:<") || !page.contains("sent:hello"));
    let page = live.key("Enter");
    assert!(page.contains("hello") && value(&page).is_empty(), "{page}");
}

#[test]
fn undo_and_redo_walk_the_steps() {
    let mut mind = Mind::default();
    mind.remembers("a", true);
    mind.remembers("a b", true);
    assert_eq!(mind.undo("a b c").as_deref(), Some("a b"));
    assert_eq!(mind.undo("a b").as_deref(), Some("a"));
    assert_eq!(mind.undo("a"), None);
    assert_eq!(mind.redo("a").as_deref(), Some("a b"));
    let live = Live::new(|| textbox!("Note", undo, clear));
    live.typed("one");
    live.typed("one two");
    let redo = |page: &str| page.split("<button").find(|part| part.contains("aria-label=\"Redo\"")).is_some_and(|part| !part[..part.find('>').unwrap_or(0)].split('"').step_by(2).any(|name| name.contains("disabled")));
    assert!(!redo(&live.draw()));
    assert!(redo(&live.click("aria-label=\"Undo\"")));
}

#[test]
fn rules_limits_and_goals_speak() {
    let live = Live::new(|| textbox!("Note", required, live, checklist, rules: ["min_words 2", "no_links: Leave links out, please"], good: "Nice"));
    assert!(live.typed("one").contains("At least 2 words"));
    assert!(live.typed("one two").contains("Nice"));
    assert!(live.typed("see www.a.co").contains("Leave links out, please"));
    assert!(html(|| textbox!("Note", max: 3, soft_max, value: "abcde")).contains("2 too many"));
    assert!(html(|| textbox!("Note", goal: 4, value: "one two")).contains("2 of 4 words"));
    assert!(html(|| textbox!("Note", counts: ["words", "lines", "time"], value: "one two")).contains("2 words · 1 line · Under 1 min read"));
    assert!(html(|| textbox!("Note", tokens: 100, value: "12345678")).contains("~2 / 100"));
}

#[test]
fn thirty_rich_boxes_fit_on_one_page() {
    fn crowd() -> Node {
        let one = || div![
            textbox!("A", markdown, preview, undo, fullscreen, tidy), textbox!("B", prompt, voice, emoji, orbit, models: ["x", "y"], files: [("a", "50%")]), textbox!("C", chat, attach: |_| {}, stop: |_| {}),
            textbox!("D", code, copy, tools: ["indent"]), textbox!("E", float, glow, checklist, rules: ["min 3"], goal: 9),
        ];
        div![one(), one(), one(), one(), one(), one()]
    }
    let page = std::thread::Builder::new().stack_size(1024 * 1024).spawn(|| otttter_reactivity::Scope::new().render(|| crowd().to_string())).unwrap().join().unwrap();
    assert_eq!(page.matches("<textarea").count(), 30);
}
