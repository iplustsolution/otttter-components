use otttter_components::kit::ink::langs::LANGS;
use otttter_components::kit::ink::scan::HTML;
use otttter_components::kit::ink::theme::THEMES;
use otttter_components::kit::ink::words::every;
use otttter_components::kit::ink::{find, guess, read, Ink};

fn ink(code: &str, lang: &str, wanted: &str) -> Ink {
    let lines = read(code, lang);
    let same = lines.iter().flatten().find(|(_, piece)| *piece == wanted);
    same.or_else(|| lines.iter().flatten().find(|(_, piece)| piece.contains(wanted))).map(|(ink, _)| *ink).unwrap_or_else(|| panic!("{wanted:?} is split: {lines:?}"))
}

fn whole(code: &str, lang: &str) {
    let lines = read(code, lang);
    let text: Vec<String> = lines.iter().map(|line| line.iter().map(|(_, piece)| *piece).collect()).collect();
    assert_eq!(text.join("\n"), code, "{lang}");
    assert!(lines.iter().flatten().all(|(_, piece)| !piece.is_empty()), "{lang}");
    for line in &lines {
        assert!(line.windows(2).all(|pair| pair[0].0 != pair[1].0), "{lang}: neighbours of one kind {line:?}");
    }
}

fn all(code: &str, lang: &str, wanted: &[(&str, Ink)]) {
    whole(code, lang);
    for (piece, kind) in wanted {
        assert_eq!(ink(code, lang, piece), *kind, "{lang}: {piece:?} in {:?}", read(code, lang));
    }
}

#[test]
fn rust() {
    let code = "#[derive(Clone)]\npub struct User<'a> { name: &'a str }\n/* a /* b */ c */\nfn main() -> u32 {\n    let c = 'x';\n    let raw = r#\"hi \"there\" \"#;\n    println!(\"{}\", MAX); // done\n    div![class: \"box\", a.len(), 0..10, 1.5e-3f32]\n}";
    all(
        code,
        "rust",
        &[
            ("#[derive(Clone)]", Ink::Flag),
            ("pub struct", Ink::Word),
            ("User", Ink::Type),
            ("'a", Ink::Flag),
            ("name", Ink::Key),
            ("str", Ink::Type),
            ("/* a /* b */ c */", Ink::Note),
            ("main", Ink::Name),
            ("'x'", Ink::Text),
            ("r#\"hi \"there\" \"#", Ink::Text),
            ("println!", Ink::Flag),
            ("MAX", Ink::Number),
            ("// done", Ink::Note),
            ("div!", Ink::Tag),
            ("class", Ink::Key),
            ("len", Ink::Name),
            ("10", Ink::Number),
            ("1.5e-3f32", Ink::Number),
        ],
    );
    all("div[class: \"x\", span[\"hi\"]]", "rust", &[("div", Ink::Tag), ("span", Ink::Tag)]);
    all("let code = data[at];", "rs", &[("data[at];", Ink::Plain)]);
    all("let q = '\\''; b'\\n'; 'é'", "rs", &[("'\\''", Ink::Text), ("'é'", Ink::Text)]);
}

#[test]
fn script() {
    all(
        "import { x } from 'y';\nconst go = async (a) => `hi ${a.name + `in ${b}`} there`;\nconst re = /[/]a\\/b/gi, half = a / b / c;\nclass A extends B {}",
        "js",
        &[("import", Ink::Word), ("'y'", Ink::Text), ("`hi ", Ink::Text), ("${", Ink::Mark), (" there`", Ink::Text), ("/[/]a\\/b/gi", Ink::Text), ("half", Ink::Plain), ("B", Ink::Type)],
    );
    all("@Input() readonly name: string = undefined;\nfunction id<T>(x: T): T { return x }", "ts", &[("@Input", Ink::Flag), ("readonly", Ink::Word), ("string", Ink::Type), ("undefined", Ink::Number), ("id", Ink::Name)]);
    all(
        "const App = () => (\n  <Card title=\"Hi\" onClick={() => go(1)}>\n    Don't {name} <b>stop</b>\n    <img src={url} />\n  </Card>\n);\nconst after = 2;",
        "tsx",
        &[("<Card", Ink::Tag), ("title", Ink::Key), ("\"Hi\"", Ink::Text), ("Don't ", Ink::Plain), ("</Card>", Ink::Tag), ("const", Ink::Word), ("2", Ink::Number)],
    );
    all("const a = b < c && d > e;", "tsx", &[("< c", Ink::Plain)]);
}

#[test]
fn pages() {
    all(
        "<!doctype html>\n<!-- hi -->\n<a href=\"/x\" class=big data-on>text</a>\n<style>.a { color: red }</style><script>let a = 1;</script>",
        "html",
        &[("<!doctype html>", Ink::Flag), ("<!-- hi -->", Ink::Note), ("<a", Ink::Tag), ("href", Ink::Key), ("\"/x\"", Ink::Text), ("=big", Ink::Plain), (".a", Ink::Type), ("let", Ink::Word)].map(|(piece, ink)| if piece == "=big" { ("big", Ink::Text) } else { (piece, ink) }),
    );
    all(
        "@media (min-width: 40rem) {\n  .card:hover > a, #top { --gap: 1.5rem; color: #ff8800; margin: -4px calc(100% - var(--gap)); background: url(https://a.b/c.png) }\n}\n$size: 4px; /* x */ // y",
        "scss",
        &[("@media", Ink::Word), (".card", Ink::Type), (":hover", Ink::Word), ("#top", Ink::Flag), ("--gap", Ink::Flag), ("color", Ink::Key), ("#ff8800", Ink::Number), ("-4px", Ink::Number), ("calc", Ink::Name), ("https://a.b/c.png", Ink::Text), ("$size", Ink::Flag), ("// y", Ink::Note)],
    );
    all("<?php\necho \"hi {$name}\"; ?>\n<p>x</p>", "php", &[("<?php", Ink::Flag), ("echo", Ink::Word), ("$name", Ink::Key), ("<p>", Ink::Tag)]);
}

#[test]
fn data() {
    all("{\n  \"name\": \"x\", // note\n  \"n\": -1.5e3, \"ok\": true, 'a': null\n}", "json", &[("\"name\"", Ink::Key), ("\"x\"", Ink::Text), ("// note", Ink::Note), ("-1.5e3", Ink::Number), ("true", Ink::Number)]);
    all("[package]\nname = \"x\" # hi\n[[bin]]\nwhen = 2026-12-04T10:00:00Z\ndeps = { version = \"1\", optional = true }\nlong = \"\"\"\na\n\"\"\"", "toml", &[("[package]", Ink::Type), ("name", Ink::Key), ("# hi", Ink::Note), ("[[bin]]", Ink::Type), ("2026-12-04T10:00:00Z", Ink::Number), ("version", Ink::Key), ("true", Ink::Number)]);
    all(
        "name: CI # c\non:\n  push: [main, 'dev']\njobs:\n  - run: |\n      cargo test\n      echo hi\n    if: true\n    port: 3000\n    url: http://x.y/z\n    <<: *base",
        "yaml",
        &[("name", Ink::Key), ("CI", Ink::Text), ("# c", Ink::Note), ("'dev'", Ink::Text), ("cargo test", Ink::Text), ("if", Ink::Key), ("true", Ink::Number), ("3000", Ink::Number), ("http://x.y/z", Ink::Text), ("*base", Ink::Flag)],
    );
    all("# c\n[core]\nPORT=3000\nexport NAME=\"x y\"\nURL=postgres://a:b@c/d", "env", &[("# c", Ink::Note), ("[core]", Ink::Type), ("PORT", Ink::Key), ("3000", Ink::Number), ("export", Ink::Word), ("\"x y\"", Ink::Text), ("postgres", Ink::Text)]);
    all("SELECT count(*) AS n, 'it''s' FROM \"users\" -- all\nWHERE id = $1 AND age >= 18;", "sql", &[("SELECT", Ink::Word), ("count", Ink::Name), ("'it''s'", Ink::Text), ("-- all", Ink::Note), ("18", Ink::Number)]);
    all("query Me($id: ID!) { user(id: $id) { ...Name @include(if: true) } }", "graphql", &[("query", Ink::Word), ("Me", Ink::Type), ("$id", Ink::Key), ("ID", Ink::Type), ("@include", Ink::Flag)]);
}

#[test]
fn others() {
    all("@app.get(\"/\")\nasync def home(name: str = None):\n    \"\"\"Doc\n    more\"\"\"\n    return f\"hi {name}\" # x", "python", &[("@app", Ink::Flag), ("def", Ink::Word), ("home", Ink::Name), ("str", Ink::Type), ("None", Ink::Number), ("more\"\"\"", Ink::Text), ("f\"hi {name}\"", Ink::Text), ("# x", Ink::Note)]);
    all("package main\nfunc (s *Server) Run(ctx context.Context) error {\n\tdefer s.Close()\n\treturn nil\n}", "go", &[("package", Ink::Word), ("Run", Ink::Type), ("error", Ink::Type), ("Close", Ink::Type), ("nil", Ink::Number)]);
    all("@Override public int size() { return this.n; }", "java", &[("@Override", Ink::Flag), ("public", Ink::Word), ("int", Ink::Type), ("size", Ink::Name)]);
    all("data class A(val b: Int) { fun hi() = \"x ${b + 1} y\" }", "kotlin", &[("data class", Ink::Word), ("hi", Ink::Name), ("${", Ink::Mark), (" y\"", Ink::Text)]);
    all("struct V: View { var body: some View { Text(\"n \\(n + 1)!\") } }", "swift", &[("struct", Ink::Word), ("V", Ink::Type), ("some", Ink::Word), ("\\(", Ink::Mark), ("!\"", Ink::Text)]);
    all("#include <stdio.h>\n#define N 4\nint main(void) { char *s = \"a\"; return NULL; }", "c", &[("#include", Ink::Flag), ("<stdio.h>", Ink::Text), ("#define", Ink::Flag), ("int", Ink::Type), ("main", Ink::Name), ("NULL", Ink::Number)]);
    all("auto s = R\"x(a \" b)x\"; std::vector<int> v;", "c++", &[("auto", Ink::Word), ("R\"x(a \" b)x\"", Ink::Text)]);
    all("var s = $\"hi {name}!\"; var p = @\"c:\\x\"; record A(string B);", "c#", &[("var", Ink::Word), ("$\"hi ", Ink::Text), ("!\"", Ink::Text), ("@\"c:\\x\"", Ink::Text), ("string", Ink::Type)]);
    all("class Post < Base\n  def ok?(a) = puts \"x #{a} y\", :sym\nend", "ruby", &[("class", Ink::Word), ("Post", Ink::Type), ("ok?", Ink::Name), ("#{", Ink::Mark), (":sym", Ink::Number), ("end", Ink::Word)]);
    all("defmodule A do\n  @doc \"x\"\n  def go(:ok), do: nil\nend", "elixir", &[("defmodule", Ink::Word), ("@doc", Ink::Flag), (":ok", Ink::Number)]);
    all("--[[ a\nb ]]\nlocal x = nil -- c", "lua", &[("b ]]", Ink::Note), ("local", Ink::Word), ("-- c", Ink::Note)]);
}

#[test]
fn papers() {
    all("FROM rust:1.80 AS build\nCOPY --from=build /a /b\nENV PORT 3000\n# x\nCMD [\"run\"]", "docker", &[("FROM", Ink::Word), ("AS", Ink::Word), ("--from=build", Ink::Flag), ("PORT", Ink::Key), ("# x", Ink::Note), ("\"run\"", Ink::Text)]);
    all("server {\n  listen 80; # c\n  proxy_pass http://$host;\n  gzip on;\n}", "nginx", &[("server", Ink::Word), ("80", Ink::Number), ("# c", Ink::Note), ("$host", Ink::Key), ("on", Ink::Number)]);
    all("# Title\n\n- [x] a **bold** `code` [link](https://x.y)\n> quote\n\n```rust\nfn main() {}\n```\nafter", "md", &[("# Title", Ink::Word), ("**bold**", Ink::Type), ("`code`", Ink::Text), ("[link]", Ink::Key), ("> quote", Ink::Note), ("fn", Ink::Word), ("main", Ink::Name), ("after", Ink::Plain)]);
    all("--- a/x\n+++ b/x\n@@ -1 +1 @@\n-old\n+new\n same", "diff", &[("--- a/x", Ink::Key), ("@@", Ink::Flag), ("-old", Ink::Bad), ("+new", Ink::Good), (" same", Ink::Plain)]);
    all("POST /v1/x HTTP/1.1\nHost: a.b\n\n{\"a\": 1}", "http", &[("POST", Ink::Word), ("/v1/x", Ink::Text), ("Host", Ink::Key), ("\"a\"", Ink::Key)]);
    all("HTTP/1.1 404 Not Found\nX: y", "http", &[("404 Not Found", Ink::Bad), ("X", Ink::Key)]);
    all("2026-12-04T10:00:00Z ERROR db: failed status=500 path=/api/x \"boom\"\n[10:00:01] INFO GET /ok 200 12ms", "log", &[("2026-12-04T10:00:00Z", Ink::Note), ("ERROR", Ink::Bad), ("status", Ink::Key), ("500", Ink::Number), ("/api/x", Ink::Text), ("\"boom\"", Ink::Text), ("INFO", Ink::Good), ("GET", Ink::Word), ("12ms", Ink::Number)]);
    all("build: main.o\n\tcargo build\nCC := gcc", "make", &[("build", Ink::Name), ("CC", Ink::Key)]);
    all("$ ls -la\ntotal 4", "console", &[("$ ", Ink::Note), ("total 4", Ink::Plain)]);
}

const HARD: &str = "fn é(x: &'日 str) { \"未完 \\é ${ #{ \\( {$ `${`${ r#\"<a <b c='<!-- <? <script> /* /* 'x \\\n\t@ # $ : / <T,> </ > {{{ ((( [[[ 🎉🇮🇳 \"\"\" ''' ``` --- | > - : = ; ~~~ %> \u{0} \r\n # -- \"\"\"";

#[test]
fn broken_text_never_panics() {
    let names: Vec<&str> = LANGS.iter().map(|lang| lang.name).chain(["nothing", ""]).collect();
    for name in names {
        whole("", name);
        whole("\n\n", name);
        whole(HARD, name);
        let cuts: Vec<usize> = HARD.char_indices().map(|(at, _)| at).collect();
        for at in &cuts {
            whole(&HARD[*at..], name);
            whole(&HARD[..*at], name);
        }
        let mut seed = 7u32;
        let letters: Vec<char> = "\"'`<>/{}()[]#$@!-=*:;,.\\\n\t aZ0é日_%|~+&".chars().collect();
        for _ in 0..400 {
            let text: String = (0..40)
                .map(|_| {
                    seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12345);
                    letters[(seed >> 16) as usize % letters.len()]
                })
                .collect();
            whole(&text, name);
        }
        whole(&"<a>{`${(".repeat(3000), name);
    }
}

#[test]
fn word_lists_are_sorted() {
    let sorted = |list: &[&str]| assert!(list.windows(2).all(|pair| pair[0] < pair[1]), "{:?}", list.windows(2).find(|pair| pair[0] >= pair[1]));
    sorted(&HTML);
    for tongue in every() {
        sorted(tongue.words);
        sorted(tongue.types);
        sorted(tongue.fixed);
    }
}

#[test]
fn names_and_files() {
    for (file, lang) in [("src/main.rs", "rust"), ("App.tsx", "tsx"), ("Dockerfile", "dockerfile"), ("Dockerfile.dev", "dockerfile"), (".env.local", "env"), ("Cargo.lock", "toml"), ("nginx.conf", "nginx"), ("app.conf", "ini"), (".gitignore", "ignore"), ("a.b.yml", "yaml"), ("Makefile", "makefile"), ("x.svg", "xml")] {
        assert_eq!(guess(file).map(|lang| lang.name), Some(lang), "{file}");
    }
    assert!(guess("Dashboard").is_none());
    assert!(guess("Sales in Rust").is_none());
    assert!(guess("json").is_none());
    assert_eq!(find("BASH").map(|lang| lang.name), Some("shell"));
}

fn light(hex: &str) -> f64 {
    let part = |at: usize| {
        let value = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * part(1) + 0.7152 * part(3) + 0.0722 * part(5)
}

#[test]
fn every_theme_reads_well() {
    let mut weak = Vec::new();
    for theme in &THEMES {
        for color in theme.inks.iter().chain([&theme.text]) {
            let (a, b) = (light(theme.paper), light(color));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            if ratio < 4.7 {
                weak.push(format!("{} {color} {ratio:.2}", theme.name));
            }
        }
    }
    assert!(weak.is_empty(), "{weak:#?}");
}

#[test]
fn five_thousand_lines_are_quick() {
    let code = "    let total: u32 = items.iter().map(|item| item.price * 2).sum(); // add\n".repeat(5000);
    let start = std::time::Instant::now();
    let lines = read(&code, "rust");
    let took = start.elapsed();
    println!("5000 lines, {} bytes: {took:?}", code.len());
    assert_eq!(lines.len(), 5001);
    assert!(took.as_millis() < 900, "{took:?}");
}
