#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use otttter::prelude::*;
use otttter_components::kit::prose::blocks::{read, Block};
use otttter_components::kit::prose::link::safe;
use otttter_components::kit::prose::{Outline, Reader};
use otttter_components::kit::tick::prose_css::{NIGHT, SEPIA, THEMES};
use otttter_components::{badge, prose};
use otttter_components_check::html::Page;
use otttter_components_check::rules;
use std::time::{Duration, Instant};

const AWAY: &str = " target=\"_blank\" rel=\"noopener noreferrer\"";

fn shown(view: impl Fn() -> Node + 'static) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    assert!(!page.contains(" style="), "{page}");
    for sheet in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        for (open, close) in [('{', '}'), ('(', ')'), ('[', ']')] {
            assert_eq!(sheet.matches(open).count(), sheet.matches(close).count(), "{sheet}");
        }
        for token in ["MOVES", "WIDE", "SELF", "«", "»"] {
            assert!(!sheet.contains(token), "{token} in {sheet}");
        }
    }
    page
}

fn page(view: impl Fn() -> Node + 'static) -> String {
    let page = shown(view);
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}\n{page}", problems.join("\n"));
    page
}

fn body(page: &str) -> String {
    let from = page.find("<div class=\"ot-ps").and_then(|at| page[at + 5..].find("<div class=\"ot-ps").map(|next| at + 5 + next)).unwrap();
    let from = from + page[from..].find('>').unwrap() + 1;
    page[from..page.rfind("<style>").unwrap()].strip_suffix("</div>").unwrap().to_string()
}

fn html(text: &str) -> String {
    let text = text.to_string();
    body(&page(move || prose!(markdown: text.clone()))).replace(AWAY, "")
}

fn live(text: &str) -> String {
    let text = text.to_string();
    let html = body(&page(move || prose!(markdown: text.clone(), streaming)));
    html.replace(AWAY, "").replace("<span class=\"ot-ps-caret\" aria-hidden=\"true\"></span>", "|")
}

#[test]
fn a_plain_one_keeps_its_old_look_without_a_sheet() {
    let page = page(|| prose![h3!["Install"], p!["Run ", code!["cargo add"], "."], ul![li!["Fast"]]]);
    assert!(!page.contains("<style"), "{page}");
    assert!(page.contains("[&amp;_h3]:mb-3") || page.contains("[&_h3]:mb-3"), "{page}");
    assert!(!page.contains("_blockquote]") && !page.contains("_table]"), "{page}");
    assert!(page.contains("max-w-[65ch]") && page.contains("text-base leading-7"));
    let wide = shown(|| prose![p!["Hi"], wide, center, lg, class: "p-2", id: "me", "data-x": "1"]);
    assert!(wide.contains("max-w-none") && wide.contains("mx-auto") && wide.contains("text-lg leading-8") && wide.contains("p-2") && wide.contains("id=\"me\"") && wide.contains("data-x=\"1\""), "{wide}");
    let full = otttter_components::kit::Prose::<String>::default().class();
    assert!(["_h1]", "_table]", "_img]", "_hr]"].iter().all(|tag| full.contains(tag)));
}

#[test]
fn inline_marks_follow_the_rules() {
    for (from, to) in [
        ("*a* _b_ **c** __d__", "<p><em>a</em> <em>b</em> <strong>c</strong> <strong>d</strong></p>"),
        ("***both***", "<p><em><strong>both</strong></em></p>"),
        ("**bold *in* it**", "<p><strong>bold <em>in</em> it</strong></p>"),
        ("*a **b***", "<p><em>a <strong>b</strong></em></p>"),
        ("snake_case_name and 2 * 3 * 4", "<p>snake_case_name and 2 * 3 * 4</p>"),
        ("**not closed", "<p>**not closed</p>"),
        ("~~gone~~ ==seen== a = b", "<p><del>gone</del> <mark>seen</mark> a = b</p>"),
        ("`a*b*` ``x ` y``", "<p><code>a*b*</code> <code>x ` y</code></p>"),
        ("a `b", "<p>a `b</p>"),
        ("\\*no\\* \\_", "<p>*no* _</p>"),
        ("a  \nb\\\nc\nd", "<p>a<br>b<br>c\nd</p>"),
        ("&copy; &amp; &#65; &nope;", "<p>© &amp; A &amp;nope;</p>"),
        ("<kbd>Ctrl</kbd> H<sub>2</sub>O<br/>x", "<p><kbd>Ctrl</kbd> H<sub>2</sub>O<br>x</p>"),
        ("**重要。**这", "<p><strong>重要。</strong>这</p>"),
        ("a <!-- secret --> b", "<p>a  b</p>"),
    ] {
        assert_eq!(html(from), to, "{from}");
    }
}

#[test]
fn links_and_pictures_are_read_and_checked() {
    for (from, to) in [
        ("[a](/b)", "<p><a href=\"/b\">a</a></p>"),
        ("[a *b*](</x y> \"T\")", "<p><a href=\"/x%20y\" title=\"T\">a <em>b</em></a></p>"),
        ("[w](https://e.org/a_(b))", "<p><a href=\"https://e.org/a_(b)\">w</a></p>"),
        ("see https://e.org/x). www.e.org, ok", "<p>see <a href=\"https://e.org/x\">https://e.org/x</a>). <a href=\"https://www.e.org\">www.e.org</a>, ok</p>"),
        ("<https://e.org> <me@e.org>", "<p><a href=\"https://e.org\">https://e.org</a> <a href=\"mailto:me@e.org\">me@e.org</a></p>"),
        ("[One][x] [x] [X][]\n\n[x]: /to 'Hi'", "<p><a href=\"/to\" title=\"Hi\">One</a> <a href=\"/to\" title=\"Hi\">x</a> <a href=\"/to\" title=\"Hi\">X</a></p>"),
        ("[a [b](/c) d](/e)", "<p>[a <a href=\"/c\">b</a> d](/e)</p>"),
        ("[not a link] (x)", "<p>[not a link] (x)</p>"),
        ("[https://a.org](/b)", "<p><a href=\"/b\">https://a.org</a></p>"),
    ] {
        assert_eq!(html(from), to, "{from}");
    }
    let picture = html("![A lake](/a.avif \"At dawn\")");
    assert!(picture.starts_with("<figure><img src=\"/a.avif\" alt=\"A lake\"") && picture.contains("<figcaption>At dawn</figcaption>"), "{picture}");
    assert!(html("Hi ![*A* b](/a.avif) there").contains("alt=\"A b\""));
    let away = page(|| prose!(markdown: "[a](https://e.org) [b](/c)", external));
    assert_eq!((away.matches(AWAY).count(), away.matches("opens in a new tab").count()), (1, 1), "{away}");
}

#[test]
fn unsafe_addresses_and_html_never_get_through() {
    for bad in ["javascript:alert(1)", "JaVaScRiPt:alert(1)", " java\tscript:alert(1)", "java\nscript:x", "data:text/html,x", "vbscript:x", "file:///etc", "\u{1}javascript:x", "blob:x", "x:y"] {
        assert_eq!(safe(bad), None, "{bad:?}");
    }
    for good in ["https://a.org", "HTTP://a.org", "mailto:a@b.c", "tel:+1", "/a:b", "#a:b", "a/b:c", "?q=a:b", "", "//a.org", "../up"] {
        assert!(safe(good).is_some(), "{good}");
    }
    for bad in [
        "[x](javascript:alert(1))",
        "[x](javascript&#58;alert(1))",
        "[x](&#x6A;avascript:alert(1))",
        "[x](java\\script:alert(1))",
        "<javascript:alert(1)>",
        "![x](data:image/svg+xml,<svg onload=alert(1)>)",
        "[x]\n\n[x]: javascript:alert(1)",
        "<script>alert(1)</script>",
        "<img src=x onerror=alert(1)>",
        "<a href=\"javascript:x\">y</a>",
        "<style>body{display:none}</style>",
        "```\n</code></pre><script>x</script>\n```",
        "```\"><script>x</script>\nx\n```",
        "# <script>x</script> {#a}",
        "| <script> | b |\n|---|---|\n| <img onerror=x> | c |",
        "> [!NOTE] <script>x</script>\n> hi",
        "[a](/x\"onclick=\"y)",
        "[^\"><script>]: x\n\nhi[^\"><script>]",
    ] {
        let text = bad.to_string();
        let page = page(move || prose!(markdown: text.clone(), anchors, toc));
        let parsed = Page::parse(&page);
        for element in &parsed.elements {
            assert!(!matches!(element.tag.as_str(), "script" | "iframe" | "object"), "{bad}\n{page}");
            assert!(element.attrs.iter().all(|(name, _)| !name.starts_with("on")), "{bad}\n{page}");
            for name in ["href", "src"] {
                let to = element.attr(name).unwrap_or_default().to_lowercase();
                assert!(!to.contains("javascript:") && !to.starts_with("data:"), "{bad}\n{page}");
            }
        }
        assert_eq!(page.matches("<style").count(), 1, "{bad}\n{page}");
    }
}

#[test]
fn blocks_follow_the_rules() {
    for (from, to) in [
        ("# A #\n## B\nText", "<h1>A</h1><h2>B</h2><p>Text</p>"),
        ("Title\n===\nSmall\n---", "<h1>Title</h1><h2>Small</h2>"),
        ("#no\n\n####### seven", "<p>#no</p><p>####### seven</p>"),
        ("a\n\n---\n\n* * *", "<p>a</p><hr><hr>"),
        ("- a\n- b", "<ul><li>a</li><li>b</li></ul>"),
        ("- a\n\n- b", "<ul><li><p>a</p></li><li><p>b</p></li></ul>"),
        ("- a\n  - b\n    - c\n- d", "<ul><li>a<ul><li>b<ul><li>c</li></ul></li></ul></li><li>d</li></ul>"),
        ("3. a\n4. b", "<ol start=\"3\"><li>a</li><li>b</li></ol>"),
        ("1. a\n\n   more\n2. b", "<ol><li><p>a</p><p>more</p></li><li><p>b</p></li></ol>"),
        ("- a\n* b", "<ul><li>a</li></ul><ul><li>b</li></ul>"),
        ("Year\n1999. x", "<p>Year\n1999. x</p>"),
        ("Hi\n- a", "<p>Hi</p><ul><li>a</li></ul>"),
        ("- a\nlazy", "<ul><li>a\nlazy</li></ul>"),
        ("> a\n> b\nlazy\n\nout", "<blockquote><p>a\nb\nlazy</p></blockquote><p>out</p>"),
        ("> - a\n>   - b\n> > c", "<blockquote><ul><li>a<ul><li>b</li></ul></li></ul><blockquote><p>c</p></blockquote></blockquote>"),
        ("---\ntitle: X\n---\nHi", "<p>Hi</p>"),
        ("<!-- a\nb -->\nHi", "<p>Hi</p>"),
        ("a\r\nb\r\n\r\nc", "<p>a\nb</p><p>c</p>"),
        ("", ""),
        ("   \n\t\n", ""),
    ] {
        assert_eq!(html(from), to, "{from}");
    }
}

#[test]
fn code_is_kept_as_written_and_colored() {
    let code = html("```rust title=\"main.rs\"\nfn main() {\n\n    let a = \"<b>\";\n}\n```\nafter");
    assert!(code.contains("<span>main.rs</span>") && code.contains("aria-label=\"Code: main.rs\"") && code.contains("class=\"ot-ik-w\">fn</span>"), "{code}");
    assert!(code.contains("&lt;b&gt;") && code.ends_with("<p>after</p>"), "{code}");
    let bare = html("~~~\n**x**\n```\n~~~");
    assert!(bare.contains("<code>**x**\n```</code>") && !bare.contains("ot-ps-cap"), "{bare}");
    assert!(html("    a\n\n      b\nend").contains("<code>a\n\n  b</code>"));
    assert!(html("- x\n\n  ```\n  a\n    b\n  ```").contains("<code>a\n  b</code>"));
    let diff = html("```diff\n+new\n-old\n same\n```");
    assert!(diff.contains("data-ps-say=\"add\"") && diff.contains("data-ps-say=\"cut\""), "{diff}");
    assert!(html("```made-up\nx y\n```").contains("<span>made-up</span>"));
}

#[test]
fn tables_tasks_and_callouts_like_github() {
    let table = html("| A | B |\n|:--|--:|\n| 1 | a \\| b |\n| `x` |\n\nend");
    assert!(table.contains("<th scope=\"col\" data-ps-al=\"left\">A</th><th scope=\"col\" data-ps-al=\"right\">B</th>"), "{table}");
    assert!(table.contains(">a | b</td>") && table.contains("<code>x</code>") && table.ends_with("<p>end</p>"), "{table}");
    assert!(html("a | b\n--|--\n1 | 2").contains("<td>2</td>"));
    assert!(html("Here:\n| a |\n|---|\n| 1 |").starts_with("<p>Here:</p><div class=\"ot-ps-roll\""));
    assert_eq!(html("a | b\nc"), "<p>a | b\nc</p>");
    let tasks = html("- [ ] a\n- [x] b\n- c");
    assert!(tasks.contains("aria-label=\"To do\"") && tasks.contains("aria-label=\"Done\"") && tasks.contains("<li>c</li>"), "{tasks}");
    for (kind, label) in [("NOTE", "Note"), ("tip", "Tip"), ("Important", "Important"), ("WARNING", "Warning"), ("CAUTION", "Caution"), ("danger", "Caution")] {
        let text = format!("> [!{kind}]\n> Body **b**");
        let html = html(&text);
        assert!(html.contains("role=\"note\"") && html.contains(&format!("<span>{label}</span>")) && html.contains("<p>Body <strong>b</strong></p>"), "{html}");
    }
    let folded = html("> [!TIP]- Open *me*\n> Inside");
    assert!(folded.starts_with("<details") && folded.contains("Open <em>me</em>") && !folded.contains(" open"), "{folded}");
    assert!(html("> [!NOPE]\n> x").contains("<blockquote><p>[!NOPE]\nx</p></blockquote>"));
}

#[test]
fn footnotes_go_there_and_back() {
    let html = html("One[^a] two[^b] again[^a] none[^z].\n\n[^b]: B text\n[^a]: A *text*\n\n    More");
    assert_eq!(html.matches("aria-label=\"Footnote 1\"").count(), 2, "{html}");
    assert!(html.contains("none[^z]"));
    let notes = &html[html.find("<section").unwrap()..];
    assert!(notes.find("A <em>text</em>").unwrap() < notes.find("B text").unwrap(), "{notes}");
    assert_eq!(notes.matches("Back to footnote 1").count(), 2, "{notes}");
    let parsed = Page::parse(&html);
    let ids: Vec<&str> = parsed.elements.iter().filter_map(|element| element.attr("id")).collect();
    for link in parsed.elements.iter().filter_map(|element| element.attr("href")) {
        assert!(ids.contains(&&link[1..]), "{link} in {html}");
    }
}

#[test]
fn headings_get_names_a_list_and_links() {
    let made = page(|| prose!(markdown: "# Top\n## Set up\n### Set up\n## Set up {#own}\n## \n[x](#set-up)", toc: "left", anchors));
    for id in ["id=\"top\"", "id=\"set-up\"", "id=\"set-up-2\"", "id=\"own\""] {
        assert_eq!(made.matches(id).count(), 1, "{id} {made}");
    }
    assert!(made.contains("data-ps-at=\"left\"") && made.contains("href=\"#own\" data-ps-in=\"0\"") && made.contains("href=\"#set-up-2\" data-ps-in=\"1\""), "{made}");
    assert!(!html("## A").contains(" id="));
    assert!(html("## A\n\n[x](#a)").contains("id=\"a\""));
    let nodes = page(|| prose![h2!["First ", em!["one"]], p!["x"], h2![id: "mine", "Second"], h3!["First one"], div![class: "not-prose p-2", h2!["Hidden"]], toc, anchors, toc_title: "Inside"]);
    assert!(nodes.contains("id=\"first-one\"") && nodes.contains("href=\"#mine\" data-ps-in=\"0\">Second") && nodes.contains("id=\"first-one-2\"") && nodes.contains("Inside") && !nodes.contains("#hidden"), "{nodes}");
    let mut outline = Outline::default();
    assert_eq!(["a", "a", "a-2", "!!", "日本"].map(|text| outline.name(2, text, None)), ["a", "a-2", "a-2-2", "part", "日本"]);
    let low = page(|| prose!(markdown: "# A\n###### B", level: 3));
    assert!(low.contains("<h3>A</h3><h6>B</h6>"), "{low}");
    assert!(!page(|| prose!(markdown: "No headings", toc)).contains("<nav"));
}

#[test]
fn a_growing_answer_always_looks_right() {
    for (from, to) in [
        ("**bold", "<p><strong>bold</strong>|</p>"),
        ("**bold*", "<p><strong>bold</strong>|</p>"),
        ("**bold**", "<p><strong>bold</strong>|</p>"),
        ("a **", "<p>a|</p>"),
        ("a *b **c", "<p>a <em>b <strong>c</strong></em>|</p>"),
        ("run `cargo a", "<p>run <code>cargo a</code>|</p>"),
        ("run `", "<p>run|</p>"),
        ("see [the do", "<p>see the do|</p>"),
        ("see [docs](https://exa", "<p>see <span>docs</span>|</p>"),
        ("see [docs](https://e.org)", "<p>see <a href=\"https://e.org\">docs</a>|</p>"),
        ("see ![pic](/a", "<p>see |</p>"),
        ("Hi\n-", "<p>Hi|</p>"),
        ("Hi\n#", "<p>Hi|</p>"),
        ("Hi\n\n1.", "<p>Hi|</p>"),
        ("- a\n- **b", "<ul><li>a</li><li><strong>b</strong>|</li></ul>"),
        ("~~x", "<p><del>x</del>|</p>"),
        ("x[^1]", "<p>x|</p>"),
        ("", "<p>|</p>"),
    ] {
        assert_eq!(live(from), to, "{from:?}");
    }
    let code = live("```rust\nlet a = 1;\n``");
    assert!(code.contains("|</code>") && !code.contains("``"), "{code}");
    for text in ["| a | b", "| a | b |\n|--", "| a | b |\n|---|---|", "| a | b |\n|---|---|\n| 1"] {
        assert!(live(text).contains("<table>") && !live(text).contains("--"), "{text}");
    }
    assert!(!html("| a | b |").contains("<table>"));
    let off = page(|| prose!(markdown: "**a", streaming: false));
    assert!(off.contains("**a") && !off.contains("ot-ps-caret") && !off.contains("aria-busy"), "{off}");
    let whole = "# Plan\n\nSome **bold *deep* text** with `code`, [a link](https://e.org \"T\") and ![p](/a.avif).\n\n> [!TIP] Hey\n> quoted\n\n1. one\n   - two\n\n| a | b |\n|---|:-:|\n| 1 | ~~2~~ |\n\n```rust\nfn main() {}\n```\n\nEnd[^1] ==x==.\n\n[^1]: Note ü 日本\n";
    for end in (0..=whole.len()).filter(|end| whole.is_char_boundary(*end)) {
        let html = live(&whole[..end]);
        assert_eq!(html.matches('|').count(), 1, "{end}: {html}");
    }
}

#[test]
fn hostile_text_is_quick_and_never_panics() {
    let big = |piece: &str, size: usize| piece.repeat(size / piece.len());
    let mut slow = Vec::new();
    for (name, text) in [
        ("open", big("[", 10_000)),
        ("both", big("[", 10_000) + &big("]", 10_000)),
        ("pictures", big("![", 200_000) + &big("](a)", 200_000)),
        ("links", big("[a](b", 200_000)),
        ("empty links", big("[](", 200_000)),
        ("images and links", big("![", 100_000) + &big("[a](b)", 100_000)),
        ("angle links", big("[](<", 200_000)),
        ("titles", big("[a](b \"", 200_000)),
        ("refs", big("[a][", 200_000) + "\n\n[z]: /z"),
        ("stars", big("*a ", 200_000)),
        ("strong", big("**a", 200_000)),
        ("nested marks", big("*a **a ", 100_000) + &big(" a** a*", 100_000)),
        ("mixed", big("a**b_c*", 200_000)),
        ("tildes", big("~~a~", 200_000)),
        ("ticks", (1..600).map(|size| "`".repeat(size) + " ").collect()),
        ("ticks closed", big("`a``", 200_000)),
        ("quotes", big(">", 200_000)),
        ("quote lines", big("> a\n", 200_000)),
        ("list", big("- ", 100_000)),
        ("steps", (0..400).map(|deep| " ".repeat(deep * 2) + "- a\n").collect()),
        ("items", big("- a\n", 200_000)),
        ("loose", big("1. a\n\n", 200_000)),
        ("table", String::from("|a|b|\n|-|-|\n") + &big("|1|2|\n", 200_000)),
        ("wide table", big("|a", 100_000) + "\n" + &big("|-", 100_000)),
        ("comments", big("<!--", 200_000)),
        ("comment lines", big("<!--\n", 200_000) + "--> x"),
        ("angles", big("<a", 200_000)),
        ("ands", big("&amp", 200_000)),
        ("notes", (0..9000).map(|at| format!("[^{at}]: x\n\na[^{at}]\n\n")).collect()),
        ("one note", big("a[^1] ", 200_000) + "\n\n[^1]: x"),
        ("defs", (0..9000).map(|at| format!("[l{at}]: /x\n")).collect()),
        ("same titles", big("# a\n", 100_000)),
        ("fences", big("```\n", 200_000)),
        ("addresses", big("https://a.org/) ", 200_000)),
        ("brackets in address", String::from("https://a.org/") + &big("(", 100_000)),
        ("underscores", big("_", 200_000)),
        ("setext", big("a\n=\n", 200_000)),
        ("nulls", big("\0a\u{feff}\r", 50_000)),
        ("wide", big("日本**語**", 200_000)),
        ("joined", big("👩‍👩‍👧 नमस्ते ", 200_000)),
    ] {
        let begun = Instant::now();
        let copy = text.clone();
        shown(move || prose!(markdown: copy.clone(), anchors));
        let calm = begun.elapsed();
        let begun = Instant::now();
        shown(move || prose!(markdown: text.clone(), streaming));
        let worst = calm.max(begun.elapsed());
        if worst > Duration::from_secs(4) {
            slow.push(format!("{name}: {worst:?}"));
        }
    }
    assert!(slow.is_empty(), "{slow:?}");
}

#[test]
fn a_megabyte_is_read_quickly() {
    let piece = "## A title here\n\nSome **bold** words, *slanted* ones, `code` and a [link](https://e.org/a) in a normal line of text.\n\n- one\n- two\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n";
    let text = piece.repeat(1_000_000 / piece.len());
    let begun = Instant::now();
    let doc = read(&text, false);
    let blocks = begun.elapsed();
    assert_eq!(doc.blocks.len(), 4 * (1_000_000 / piece.len()));
    let begun = Instant::now();
    shown(move || prose!(markdown: text.clone()));
    println!("blocks {blocks:?}, whole page {:?}", begun.elapsed());
    assert!(blocks < Duration::from_secs(5));
}

#[test]
fn odd_text_never_breaks_it() {
    let mut seed = 7_u64;
    let pieces = ["*", "**", "_", "`", "```", "\n", "\n\n", "[", "]", "(", ")", "!", "<", ">", "#", "- ", "1. ", "|", "---", "a", " ", "    ", "\t", "\\", "&", ";", "é", "日", "👩‍👩‍👧", "~~", "==", "[^1]", "[^1]: ", "http://a", "www.", "<!--", "-->", "[!NOTE]", "{#", "}", "\"", "[x]", ": ", "\r\n", "<br", "<kbd>", "</kbd>"];
    for _ in 0..1500 {
        let mut text = String::new();
        for _ in 0..24 {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            text.push_str(pieces[(seed >> 33) as usize % pieces.len()]);
        }
        let copy = text.clone();
        shown(move || prose!(markdown: copy.clone(), anchors, toc));
        shown(move || prose!(markdown: text.clone(), streaming));
    }
}

#[test]
fn every_theme_and_option_draws() {
    for theme in THEMES.iter().map(|theme| theme.name).chain(["nonsense"]) {
        let page = page(move || prose!(markdown: "# A\n\nText\n\n```rust\nlet a = 1;\n```", theme: theme, center));
        assert!(page.contains("ot-ps-code"), "{page}");
        assert_eq!(page.contains(&format!("data-ps=\"{theme}\"")), !matches!(theme, "" | "nonsense"));
    }
    let all = page(|| prose!(markdown: "Hello world\n\n---\n\nMore", dropcap, lead, justify, hyphens, numbered, striped, breakout, external, focus, invert, paper, progress, time, fold: 12, measure: 70, leading: 1.9, columns: 2, hr: "wave", links: "marker", font: "Iowan Old Style", accent: "#0f766e", more: "All of it", less: "Less"));
    for part in ["data-ps-on=\"dropcap lead justify", "1 min read", "--ps-fold:12rem", "--ps-measure:70ch", "--ps-lead:1.9", "--ps-cols:2", "'Iowan Old Style'", "--ps-h:#0f766e", "data-ps-hr=\"wave\"", "data-ps-a=\"marker\"", "All of it", "ot-ps-bar"] {
        assert!(all.contains(part), "{part} in {all}");
    }
    let odd = page(|| prose!(markdown: "x", accent: "red;}body{display:none", font: "a'}</style><script>", measure: f64::NAN, fold: -4, hr: "zz", columns: 900));
    assert!(!odd.contains("body{") && !odd.contains("<script>") && odd.contains("--ps-fold:6rem") && odd.contains("--ps-cols:6"), "{odd}");
    assert!(!page(|| prose!(markdown: "नमस्ते दुनिया", dropcap)).contains("data-ps-on"));
    let kids = page(|| prose!(theme: "docs", p!["One ", badge!("New")], h2!["Two"], numbered, class: "mt-4", id: "x", "data-y": "z"));
    assert!(kids.contains("id=\"x\"") && kids.contains("data-y=\"z\"") && kids.contains("mt-4") && kids.contains("<h2>Two</h2>"), "{kids}");
}

#[test]
fn the_reader_can_choose_and_copy() {
    let page = page(|| prose!(markdown: "```sh\nls\n```\n\n    x", copy, controls, remember: "reading"));
    assert_eq!(page.matches("class=\"ot-ps-copy\"").count(), 2, "{page}");
    assert!(!page.contains("data-ps-copy") && !page.contains("data-ps-do=") && page.contains("aria-label=\"Reading settings\""), "{page}");
    let reader = Reader::default().press("zoom:1").press("zoom:1").press("face:2").press("dye:3");
    assert_eq!(Reader::read(&reader.text()), reader);
    assert_eq!((reader.zoom, reader.face, reader.dye), (2, 2, 3));
    assert_eq!(Reader::read("99 99 -4"), Reader { zoom: 3, face: 2, dye: 0 });
    assert_eq!(Reader::read("junk"), Reader::default());
    assert_eq!(reader.press("what"), reader);
    assert_eq!(reader.press("zoom:9").zoom, 3);
}

#[test]
fn text_is_easy_to_read_in_every_theme() {
    fn bright(code: &str) -> f64 {
        let part = |at: usize| {
            let part = f64::from(u8::from_str_radix(&code[at..at + 2], 16).unwrap()) / 255.0;
            if part <= 0.04045 { part / 12.92 } else { ((part + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
    }
    let find = |vars: &str, name: &str, dark: bool| {
        let key = format!("[--ps-{name}:");
        let own = |dark: bool| vars.split(' ').find(|part| part.starts_with(if dark { "dark:" } else { "[" }) && part.contains(&key)).map(|part| part.rsplit(':').next().unwrap().trim_end_matches(']').to_string());
        let code = own(dark).or_else(|| own(false)).unwrap();
        if code.len() == 4 { code.chars().flat_map(|c| if c == '#' { vec![c] } else { vec![c, c] }).collect() } else { code }
    };
    for (name, vars) in THEMES.iter().map(|theme| (theme.name, theme.vars)).chain([("night", NIGHT), ("sepia", SEPIA)]) {
        for dark in [false, true] {
            let paper = bright(&find(vars, "paper", dark));
            for (ink, least) in [("ink", 7.0), ("text", 7.0), ("dim", 4.5)] {
                let ink_light = bright(&find(vars, ink, dark));
                let contrast = (ink_light.max(paper) + 0.05) / (ink_light.min(paper) + 0.05);
                assert!(contrast >= least, "{name} dark={dark} {ink}: {contrast:.2}");
            }
        }
    }
}

#[test]
fn the_parts_can_be_used_alone() {
    let doc = read("# A {#b}\n\ntext", false);
    assert_eq!(doc.blocks, [Block::Heading { level: 1, text: "A".into(), id: Some("b".into()) }, Block::Text("text".into())]);
}
