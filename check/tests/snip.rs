#![recursion_limit = "4096"]

#[macro_use]
extern crate otttter;

use std::cell::RefCell;
use std::collections::HashMap;

use otttter::prelude::*;
use otttter_components::kit::entry::teller;
use otttter_components::kit::facts::tells;
use otttter_components::kit::ink::shell::shell;
use otttter_components::kit::ink::Ink;
use otttter_components::kit::snip::guard::{blot, cut, heart, paint, password, spots};
use otttter_components::kit::snip::quote::{clip, quote, read, Fill, Place, Sort, Tongue};
use otttter_components::kit::snip::tools::{chosen, convert, install, packages};
use otttter_components::kit::snip::{guess, Deed, Kit, Wish};
use otttter_components::kit::tick::{Act, Ask, Deeds, Engine, Mind, Press};
use otttter_components::kit::Snippet;
use otttter_components::{badge, cliflag, fillin, icons, snippet, webcall};
use otttter_components_check::html::Page;
use otttter_components_check::rules;

const EVIL: [&str; 14] = [
    "'; rm -rf /",
    "$(touch pwned)",
    "`id`",
    "a\"; echo b",
    "$HOME",
    "a b  c",
    "\\",
    "x\\'y",
    "!!",
    "*",
    "a && b | c > d",
    "#no",
    "~/x",
    "=ls",
];

thread_local!(static HEARD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) });

fn hear(text: impl ToString) {
    HEARD.with(|all| all.borrow_mut().push(text.to_string()));
}

fn heard() -> Vec<String> {
    HEARD.with(|all| std::mem::take(&mut *all.borrow_mut()))
}

fn page(view: fn() -> Node) -> String {
    let page = otttter_reactivity::Scope::new().render(view).to_string();
    let problems = rules::problems(&Page::parse(&page));
    assert!(problems.is_empty(), "{}", problems.join("\n"));
    for css in page.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        assert_eq!(css.matches('{').count(), css.matches('}').count());
        assert_eq!(css.matches('(').count(), css.matches(')').count());
    }
    page
}

fn bare(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some((before, after)) = rest.split_once("<style>") {
        out += before;
        rest = after.split_once("</style>").map_or("", |(_, rest)| rest);
    }
    out + rest
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

fn text(code: &str, tongue: Tongue, fills: &[(&str, &str)]) -> Result<String, String> {
    let known: Vec<String> = fills.iter().map(|(name, _)| name.to_string()).collect();
    clip(&read(code, tongue, &known), tongue, false, &|name| match fills.iter().find(|(known, _)| *known == name) {
        Some((_, "")) => Fill::Lost,
        Some((_, "-")) => Fill::Skip,
        Some((_, value)) => Fill::Text(value.to_string()),
        None => Fill::Lost,
    })
}

fn posix(code: &str, fills: &[(&str, &str)]) -> String {
    text(code, Tongue::Posix, fills).unwrap()
}

struct Hand {
    kit: Kit,
    mind: Mind,
    now: String,
}

impl Hand {
    fn new(words: &[&'static str], set: impl FnOnce(&mut Snippet<()>)) -> Hand {
        let mut p = Snippet::<()>::default();
        words.iter().for_each(|word| p.look.set_in(word, Snippet::<()>::WORDS));
        set(&mut p);
        Hand { kit: Kit::new(p, "u").0, mind: Mind::default(), now: String::new() }
    }

    fn with(&mut self, deed: Deed, press: Press) -> Deeds<String> {
        let mut deeds = self.kit.act(&mut self.mind, &self.now, &Act::Snip(deed), &press);
        if let Some(new) = deeds.value.clone() {
            self.now = new;
        }
        std::mem::take(&mut deeds.calls).into_iter().for_each(|call| call());
        deeds
    }

    fn go(&mut self, deed: Deed) -> Deeds<String> {
        self.with(deed, Press::default())
    }

    fn key(&mut self, deed: Deed, key: &str) -> Deeds<String> {
        self.with(deed, Press { key: key.into(), ..Press::default() })
    }

    fn fill(&mut self, name: &str, value: &str) {
        self.with(Deed::Fill(name.into()), Press { value: value.into(), ..Press::default() });
    }

    fn copy(&mut self, key: &str) -> Option<String> {
        match self.go(Deed::Copy(key.into())).ask {
            Some(Ask::Snip(Wish::Copy(key, text))) => {
                self.go(Deed::Wrote(key, text.clone(), true));
                Some(text)
            }
            _ => None,
        }
    }
}

fn one_word(text: &str) -> Option<String> {
    let mut out = String::new();
    let mut left = text.chars().peekable();
    let mut start = true;
    while let Some(c) = left.next() {
        match c {
            '\'' => loop {
                match left.next()? {
                    '\'' => break,
                    c => out.push(c),
                }
            },
            '"' => loop {
                match left.next()? {
                    '"' => break,
                    '\\' => match left.next()? {
                        c @ ('$' | '`' | '"' | '\\') => out.push(c),
                        c => out.extend(['\\', c]),
                    },
                    '$' | '`' | '!' => return None,
                    c => out.push(c),
                }
            },
            '$' if left.peek() == Some(&'\'') => {
                left.next();
                loop {
                    match left.next()? {
                        '\'' => break,
                        '\\' => match left.next()? {
                            c @ ('\\' | '\'' | '"') => out.push(c),
                            _ => return None,
                        },
                        c => out.push(c),
                    }
                }
            }
            '\\' => out.push(left.next()?),
            '~' | '#' | '=' if start => return None,
            c if c.is_whitespace() || "$`&|;<>()*?[]{}!".contains(c) => return None,
            c => out.push(c),
        }
        start = false;
    }
    Some(out)
}

fn here(body: &str) -> Option<String> {
    let mut out = String::new();
    let mut left = body.chars().peekable();
    while let Some(c) = left.next() {
        match c {
            '\\' if left.peek().is_some_and(|c| "$`\\".contains(*c)) => out.extend(left.next()),
            '$' | '`' => return None,
            c => out.push(c),
        }
    }
    Some(out)
}

#[test]
fn hostile_values_stay_one_plain_word() {
    let templates = [
        ("printf %s ", "{x}", ""),
        ("printf %s ", "\"{x}\"", ""),
        ("printf %s ", "'{x}'", ""),
        ("printf %s ", "$'{x}'", ""),
        ("printf %s \"$(printf %s ", "{x}", ")\""),
        ("printf %s \"$(printf %s ", "\"{x}\"", ")\""),
        ("printf %s ", "''{x}", ""),
        ("A=", "{x}", "; printf %s \"$A\""),
    ];
    for evil in EVIL {
        for (before, word, after) in templates {
            let made = posix(&format!("{before}{word}{after}"), &[("x", evil)]);
            let inner = made.strip_prefix(before).and_then(|rest| rest.strip_suffix(after)).unwrap();
            assert_eq!(one_word(inner).as_deref(), Some(evil), "{before}{word}{after} gave {made}");
        }
        let made = posix("cat <<EOF\n{x}\nEOF", &[("x", evil)]);
        let body = made.strip_prefix("cat <<EOF\n").and_then(|rest| rest.strip_suffix("\nEOF")).unwrap();
        assert_eq!(here(body).as_deref(), Some(evil), "{made}");
        assert_eq!(posix("cat <<'EOF'\n{x}\nEOF", &[("x", evil)]), format!("cat <<'EOF'\n{evil}\nEOF"));
    }
    assert_eq!(one_word("'a'; b"), None);
    assert_eq!(one_word("\"$(b)\""), None);
    assert_eq!(here("$(b)"), None);
}

#[test]
fn quoting_is_quiet_for_simple_values_and_strict_for_others() {
    assert_eq!(posix("otttter new {name}", &[("name", "my-app")]), "otttter new my-app");
    assert_eq!(posix("otttter new {name}", &[("name", "my app")]), "otttter new 'my app'");
    assert_eq!(posix("otttter new {name}", &[("name", "'; rm -rf /")]), "otttter new ''\\''; rm -rf /'");
    assert_eq!(posix("git commit -m \"{m}\"", &[("m", "it's fine")]), "git commit -m \"it's fine\"");
    assert_eq!(posix("git commit -m \"{m}\"", &[("m", "a $b")]), "git commit -m \"\"'a $b'\"\"");
    assert_eq!(posix("run --name={n}", &[("n", "a b")]), "run --name='a b'");
    assert_eq!(quote("a\nb\u{1b}[201~\rc", Tongue::Posix, Place::Bare, true, true), "'a b[201~c'");
    assert_eq!(quote("a\u{202e}b", Tongue::Posix, Place::Bare, true, true), "ab");
    assert_eq!(quote("", Tongue::Posix, Place::Bare, true, true), "''");
    assert_eq!(quote("FOO=bar", Tongue::Posix, Place::Bare, true, true), "FOO=bar");
}

#[test]
fn windows_shells_have_their_own_quotes() {
    let power = |code: &str, value: &str| text(code, Tongue::Power, &[("x", value)]).unwrap();
    assert_eq!(power("echo {x}", "it's; calc"), "echo 'it''s; calc'");
    assert_eq!(power("echo {x}", "a\u{2019}; calc"), "echo 'a\u{2019}\u{2019}; calc'");
    assert_eq!(power("echo \"{x}\"", "$(calc) \"b\""), "echo \"`$(calc) `\"b`\"\"");
    assert_eq!(power("echo '{x}'", "it's"), "echo 'it''s'");
    assert_eq!(power("cd {x}.txt", "a b"), "cd a` b.txt");
    let batch = |code: &str, value: &str| text(code, Tongue::Batch, &[("x", value)]).unwrap();
    assert_eq!(batch("echo {x}", "a & calc"), "echo \"a & calc\"");
    assert_eq!(batch("echo {x}", "a\" & calc"), "echo \"a\"\" & calc\"");
    assert_eq!(batch("echo {x}", "%PATH%"), "echo \"\"^%\"PATH\"^%\"\"");
    assert_eq!(batch("cd {x}", "C:\\my dir\\"), "cd \"C:\\my dir\\\\\"");
    assert_eq!(Tongue::of("PS C:\\>"), Tongue::Power);
    assert_eq!(Tongue::of("PS>"), Tongue::Power);
    assert_eq!(Tongue::of("C:\\Users>"), Tongue::Batch);
    assert_eq!(Tongue::of("$"), Tongue::Posix);
    assert_eq!(Tongue::of("é:>"), Tongue::Posix);
}

#[test]
fn prompts_comments_and_results_are_not_copied() {
    assert_eq!(posix("# get it\ngit clone x\n\n# run it\ncd x", &[]), "git clone x\ncd x");
    assert_eq!(posix("a\n\nb\n", &[]), "a\n\nb");
    assert_eq!(posix("$ npm i\nadded 3 packages\n$ npm test", &[]), "npm i\nnpm test");
    assert_eq!(posix("$ cat <<EOF\n> # kept\n> EOF\nout", &[]), "cat <<EOF\n# kept\nEOF");
    assert_eq!(posix("echo '# not a note\n# still not'", &[]), "echo '# not a note\n# still not'");
    assert_eq!(posix("cat <<EOF\n# kept\nEOF", &[]), "cat <<EOF\n# kept\nEOF");
    assert_eq!(posix("#!/bin/sh\n# kept\nls", &[]), "#!/bin/sh\n# kept\nls");
    assert_eq!(posix("curl x \\\n  -H 'a: b'", &[]), "curl x \\\n  -H 'a: b'");
    assert_eq!(posix("ls # list", &[]), "ls # list");
    assert_eq!(text("# markdown\nx", Tongue::Plain, &[]).unwrap(), "# markdown\nx");
    assert_eq!(text(":: note\ndir", Tongue::Batch, &[]).unwrap(), "dir");
    let rows = read("curl x \\\n  -d y\nls", Tongue::Posix, &[]);
    assert_eq!(rows.iter().map(|row| row.sort).collect::<Vec<_>>(), [Sort::Command, Sort::More, Sort::Command]);
    assert_eq!(read("$ a\n> b\nc", Tongue::Posix, &[])[1].sort, Sort::Result);
}

#[test]
fn blanks_are_found_only_where_they_are_named() {
    assert_eq!(posix("find . -exec rm {} \\; ${name} {other} {name}", &[("name", "x")]), "find . -exec rm {} \\; ${name} {other} x");
    assert_eq!(text("a {name}", Tongue::Posix, &[("name", "")]), Err("name".into()));
    assert_eq!(posix("a {name} b", &[("name", "-")]), "a b");
    assert_eq!(posix("a {name}", &[("name", "-")]), "a");
    assert_eq!(posix("# say {name}\na", &[("name", "")]), "a");
}

#[test]
fn packages_turn_into_every_tool() {
    let made = |tool: &str| install(tool, &packages(&names(&["react @types/node"])), None, false, false).unwrap();
    assert_eq!(made("npm"), "npm install react @types/node");
    assert_eq!(made("pnpm"), "pnpm add react @types/node");
    assert_eq!(made("yarn"), "yarn add react @types/node");
    assert_eq!(made("bun"), "bun add react @types/node");
    assert_eq!(made("deno"), "deno add npm:react npm:@types/node");
    let one = |tool: &str, version: Option<&str>, dev, global| install(tool, &names(&["foo"]), version, dev, global).unwrap();
    assert_eq!(one("cargo", Some("1.2"), false, false), "cargo add foo@1.2");
    assert_eq!(one("cargo install", None, false, false), "cargo install foo");
    assert_eq!(one("pip", Some("1.2"), false, false), "pip install foo==1.2");
    assert_eq!(one("uv", None, true, false), "uv add --dev foo");
    assert_eq!(one("brew", None, false, false), "brew install foo");
    assert_eq!(one("apt", Some("1.2"), false, false), "sudo apt install foo=1.2");
    assert_eq!(one("winget", Some("1.2"), false, false), "winget install foo --version 1.2");
    assert_eq!(one("docker", Some("1.2"), false, false), "docker pull foo:1.2");
    assert_eq!(one("go", None, false, true), "go install foo@latest");
    assert_eq!(one("yarn", None, false, true), "yarn global add foo");
    assert_eq!(one("npm", Some("{version}"), true, false), "npm install -D foo@{version}");
    assert_eq!(install("npm", &names(&["react@^18"]), None, false, false).unwrap(), "npm install 'react@^18'");
    assert_eq!(install("pip", &names(&["django@4"]), None, false, false).unwrap(), "pip install django==4");
    assert_eq!(install("npm", &packages(&names(&["'; rm -rf /"])), None, false, false).unwrap(), "npm install ''\\''; rm -rf /'");
    assert_eq!(install("winget", &packages(&names(&["x'; calc"])), None, false, false).unwrap(), "winget install 'x''; calc'");
    assert!(install("nothing", &names(&["x"]), None, false, false).is_none());
    assert_eq!(chosen(&names(&["js", "npm", "cargo"])), ["npm", "pnpm", "yarn", "bun", "deno", "cargo"]);
}

#[test]
fn npm_commands_are_translated() {
    let cases = [
        ("npm install", ["pnpm install", "yarn install", "bun install", "deno install"]),
        ("npm i -D vite", ["pnpm add -D vite", "yarn add -D vite", "bun add -d vite", "deno add --dev npm:vite"]),
        ("npm install -g x", ["pnpm add -g x", "yarn global add x", "bun add -g x", "deno install -g npm:x"]),
        ("npm rm x", ["pnpm remove x", "yarn remove x", "bun remove x", "deno remove npm:x"]),
        ("npm run dev -- --port 3", ["pnpm run dev --port 3", "yarn dev --port 3", "bun run dev --port 3", "deno task dev --port 3"]),
        ("npm test", ["pnpm run test", "yarn test", "bun run test", "deno task test"]),
        ("npx -y cowsay 'hi there'", ["pnpm dlx cowsay 'hi there'", "yarn dlx cowsay 'hi there'", "bunx cowsay 'hi there'", "deno run -A npm:cowsay 'hi there'"]),
        ("npm create vite@latest app -- --template vue", ["pnpm create vite@latest app --template vue", "yarn create vite app --template vue", "bun create vite@latest app --template vue", "deno init --npm vite@latest app --template vue"]),
        ("npm ci", ["pnpm install --frozen-lockfile", "yarn install --frozen-lockfile", "bun install --frozen-lockfile", "deno install --frozen"]),
        ("cd app && npm i x", ["cd app && pnpm add x", "cd app && yarn add x", "cd app && bun add x", "cd app && deno add npm:x"]),
    ];
    for (from, all) in cases {
        for (tool, to) in ["pnpm", "yarn", "bun", "deno"].into_iter().zip(all) {
            assert_eq!(convert(tool, from).as_deref(), Some(to), "{from} for {tool}");
        }
        assert_eq!(convert("npm", from).as_deref(), Some(from));
    }
    assert_eq!(convert("yarn", "npm audit fix"), None);
    assert_eq!(convert("cargo", "npm i x"), None);
    assert_eq!(convert("bun", "npm i 'x; rm -rf /'").as_deref(), Some("bun add 'x; rm -rf /'"));
}

#[test]
fn secrets_are_covered_and_only_there() {
    assert_eq!(heart("sk_live_51HxT0kEnAbCd"), Some((8, 17)));
    assert_eq!(password("postgres://ada:p@ss@db.example.com:5432/app"), Some((15, 19)));
    assert_eq!(password("https://example.com/a:b@c"), None);
    let line = "API_KEY=abcdef0123";
    assert_eq!(blot(line, &spots(line, "env", &[])), "API_KEY=••••••••••");
    assert_eq!(spots("PORT=3000", "env", &[]), []);
    let url = "DATABASE_URL=postgres://a:secret@h/d";
    assert_eq!(blot(url, &spots(url, "env", &[])), "DATABASE_URL=postgres://a:••••••@h/d");
    assert_eq!(blot("x abc abc", &spots("x abc abc", "", &names(&["abc"]))), "x •••• ••••");
    assert_eq!(cut("0123456789abcdef0123456789", 6), Some(("012345".into(), "6789".into())));
    assert_eq!(cut("short", 6), None);
    assert_eq!(cut("ééééééééééééééééééééééééé", 6).map(|(head, _)| head), Some("éééééé".into()));
    assert!(paint("#ff0000").is_some() && paint("red\"/><script>").is_none() && paint("url(x)").is_none());
}

#[test]
fn covered_text_never_reaches_the_page() {
    let html = page(|| div![snippet!("curl -H 'Bearer sk_live_999' x", mask: "sk_live_999"), snippet!("sk_live_51HxT0kEnAbCd", kind: "key"), snippet!("postgres://ada:hunter22@db/app", kind: "connection")]);
    assert!(!html.contains("sk_live_999") && !html.contains("T0kEn") && !html.contains("hunter22"));
    let shown = page(|| snippet!("sk_live_51HxT0kEnAbCd", kind: "key", reveal));
    assert!(shown.contains("51HxT0kEn"));
    let gone = page(|| snippet!("sk_live_51HxT0kEnAbCd", kind: "key", reveal, masked));
    assert!(!gone.contains("51HxT0kEn"));
    let mut hand = Hand::new(&["masked"], |p| {
        p.code = Some("login s3cret".into());
        p.mask = Some("s3cret".into());
    });
    assert_eq!(hand.copy("").unwrap(), "login ••••••");
    let mut hand = Hand::new(&[], |p| {
        p.code = Some("login s3cret".into());
        p.mask = Some("s3cret".into());
    });
    assert_eq!(hand.copy("").unwrap(), "login s3cret");
}

#[test]
fn the_shell_reader_gives_back_every_byte() {
    let lines = [
        "", " ", "$ npm i -D react@18.2 # note", "FOO=bar BAZ=\"a $B c\" cargo run --release -- --x=1 | tee log 2>&1 &", "echo \"unclosed $", "echo 'unclosed", "a=$(git rev-parse HEAD) && echo ${a:-x}",
        "日本語 --é='ü' \"🦀 $X\"", "\\", "$", "${", "$(", "%PATH% C:\\x\\y.exe", "PS> $env:PATH = 'x'", "curl https://example.com/a?b=1&c=2 | sh", "((((", "2>", "'", "\"", "`a", "# all", "cargo +nightly add x@^1", "sudo -E apt-get install -y 'a b'",
    ];
    for line in lines {
        let found = shell(line);
        assert_eq!(found.iter().map(|(_, text)| *text).collect::<String>(), line);
        assert!(found.iter().all(|(_, text)| !text.is_empty()));
    }
    for at in 0..=lines[3].len() {
        let cut = &lines[3][..at];
        assert_eq!(shell(cut).iter().map(|(_, text)| *text).collect::<String>(), cut);
    }
    let long = "a \"$b\" 'c' ".repeat(20_000);
    let start = std::time::Instant::now();
    assert_eq!(shell(&long).iter().map(|(_, text)| text.len()).sum::<usize>(), long.len());
    assert!(start.elapsed().as_millis() < 1500);
}

#[test]
fn the_shell_reader_knows_the_parts() {
    let kinds = |line: &'static str| shell(line).into_iter().filter(|(ink, _)| *ink != Ink::Plain).collect::<Vec<_>>();
    assert_eq!(
        kinds("sudo cargo add serde@1.0 --features derive"),
        [(Ink::Name, "sudo"), (Ink::Name, "cargo"), (Ink::Word, "add"), (Ink::Mark, "@"), (Ink::Number, "1.0"), (Ink::Flag, "--features")]
    );
    assert_eq!(kinds("A=1 x | y"), [(Ink::Key, "A"), (Ink::Mark, "="), (Ink::Number, "1"), (Ink::Name, "x"), (Ink::Mark, "|"), (Ink::Name, "y")]);
    assert_eq!(kinds("curl -L https://a.b/c"), [(Ink::Name, "curl"), (Ink::Flag, "-L"), (Ink::Type, "https://a.b/c")]);
    assert_eq!(kinds("echo \"hi $USER\" # x"), [(Ink::Name, "echo"), (Ink::Text, "\"hi "), (Ink::Key, "$USER"), (Ink::Text, "\""), (Ink::Note, "# x")]);
    assert_eq!(kinds("$ ls > out"), [(Ink::Mark, "$ "), (Ink::Name, "ls"), (Ink::Mark, ">")]);
    assert_eq!(kinds("cd my-app"), [(Ink::Name, "cd")]);
}

#[test]
fn tabs_flags_and_blanks_change_what_is_copied() {
    let mut hand = Hand::new(&[], |p| {
        p.install = Some("otttter-ui".into());
        p.versions = Some(["1.2.0", "1.1.0"].into());
        p.flags = Some(vec![cliflag("--verbose", "Say more"), cliflag("--dry-run", "").on()].into());
        p.onchange = Some(teller(|name| hear(format!("way {name}"))));
        p.oncopy = Some(teller(|text| hear(format!("copy {text}"))));
        p.onfill = Some(tells(|name, value| hear(format!("{name}={value}"))));
    });
    assert_eq!(hand.copy("").unwrap(), "npm install otttter-ui@1.2.0 --dry-run");
    hand.go(Deed::Way("bun".into()));
    assert_eq!(hand.mind.snip.way, "next");
    hand.go(Deed::Pick("version".into(), "1.1.0".into()));
    hand.go(Deed::Flag("--verbose".into()));
    hand.go(Deed::Flag("--dry-run".into()));
    assert_eq!(hand.copy("").unwrap(), "bun add otttter-ui@1.1.0 --verbose");
    hand.go(Deed::Flag("--verbose".into()));
    assert_eq!(hand.copy("").unwrap(), "bun add otttter-ui@1.1.0");
    assert_eq!(heard(), ["copy npm install otttter-ui@1.2.0 --dry-run", "way bun", "version=1.1.0", "copy bun add otttter-ui@1.1.0 --verbose", "copy bun add otttter-ui@1.1.0"]);
    let deeds = hand.key(Deed::WayKey(4), "ArrowRight");
    assert_eq!((hand.now.as_str(), deeds.focus.as_deref()), ("npm", Some("snip-u-tab-0")));
    assert_eq!(hand.mind.snip.way, "prev");
    hand.key(Deed::WayKey(0), "End");
    assert_eq!(hand.now, "deno");
    assert_eq!(hand.key(Deed::PickKey("version".into(), 1), "ArrowDown").focus.as_deref(), Some("snip-u-in-version-0"));
}

#[test]
fn an_empty_blank_stops_the_copy() {
    let mut hand = Hand::new(&[], |p| {
        p.code = Some("git clone {url} {folder}\ncd {folder}".into());
        p.blanks = Some(vec![fillin("url"), fillin("folder").optional()].into());
    });
    let deeds = hand.go(Deed::Copy(String::new()));
    assert!(deeds.ask.is_none());
    assert_eq!(deeds.focus.as_deref(), Some("snip-u-in-url"));
    assert_eq!(hand.mind.snip.bad.as_deref(), Some("url"));
    hand.fill("url", "https://x.y/z; rm -rf ~");
    assert_eq!(hand.mind.snip.bad, None);
    assert_eq!(hand.copy("").unwrap(), "git clone 'https://x.y/z; rm -rf ~'\ncd");
    hand.fill("folder", "my dir");
    assert!(matches!(hand.key(Deed::FillKey("folder".into()), "Enter").ask, Some(Ask::Snip(Wish::Copy(_, text))) if text == "git clone 'https://x.y/z; rm -rf ~' 'my dir'\ncd 'my dir'"));
    let mut hand = Hand::new(&[], |p| {
        p.code = Some("{url}".into());
        p.prompt = Some(String::new());
        p.blanks = Some(vec![fillin("url").value("a b&c").encoded()].into());
    });
    assert_eq!(hand.copy("").unwrap(), "a%20b%26c");
}

#[test]
fn a_blank_without_a_prompt_is_still_quoted() {
    let mut hand = Hand::new(&[], |p| {
        p.code = Some("run {x}".into());
        p.prompt = Some(String::new());
        p.blanks = Some(vec![("x", "'; rm -rf /")].into());
    });
    assert_eq!(hand.copy("").unwrap(), "run ''\\''; rm -rf /'");
}

#[test]
fn copying_ticks_steps_opens_output_and_cools_down() {
    let mut hand = Hand::new(&[], |p| {
        p.steps = Some(vec![("Install", "npm i"), ("Run", "# go\nnpm run dev")].into());
        p.output = Some("ready".into());
    });
    assert_eq!(hand.copy("s1").unwrap(), "npm run dev");
    assert_eq!(hand.mind.snip.ticks, ["s1"]);
    assert!(hand.mind.snip.shown);
    assert_eq!(hand.mind.said, "Copied");
    let first = hand.mind.snip.cool;
    hand.copy("s0");
    hand.go(Deed::Cool(first));
    assert_eq!(hand.mind.snip.on.as_deref(), Some("s0"));
    hand.go(Deed::Cool(first + 1));
    assert_eq!(hand.mind.snip.on, None);
    hand.go(Deed::Reset);
    assert!(hand.mind.snip.ticks.is_empty());
    let mut hand = Hand::new(&[], |p| p.code = Some("a".into()));
    hand.go(Deed::Wrote(String::new(), "a".into(), false));
    assert_eq!((hand.mind.snip.on.clone(), hand.mind.snip.lost.as_deref()), (None, Some("")));
}

#[test]
fn one_line_can_be_copied_and_the_loop_turns() {
    let mut hand = Hand::new(&["lines"], |p| p.code = Some("# a\ncurl x \\\n  -v\nls".into()));
    assert_eq!(hand.copy("l0").unwrap(), "curl x \\\n  -v");
    assert_eq!(hand.copy("l1").unwrap(), "ls");
    let mut hand = Hand::new(&[], |p| p.cycle = Some(["a", "b"].into()));
    assert_eq!(hand.copy("").unwrap(), "a");
    hand.go(Deed::Next);
    assert_eq!(hand.copy("").unwrap(), "b");
    hand.go(Deed::Next);
    assert_eq!(hand.mind.snip.at, 0);
    hand.go(Deed::Show(1));
    assert!(hand.mind.snip.still);
}

#[test]
fn nothing_happens_while_off_or_loading() {
    for word in ["disabled", "loading"] {
        let mut hand = Hand::new(&[word], |p| {
            p.code = Some("a".into());
            p.onrun = Some(teller(hear));
        });
        assert!(hand.copy("").is_none());
        hand.go(Deed::Run);
        assert!(heard().is_empty());
    }
    let mut hand = Hand::new(&[], |p| {
        p.code = Some("a".into());
        p.output = Some("b".into());
        p.onrun = Some(teller(hear));
    });
    hand.copy("");
    assert!(!hand.mind.snip.shown);
    hand.go(Deed::Run);
    assert!(hand.mind.snip.shown);
    assert_eq!(heard(), ["a"]);
}

#[test]
fn choices_are_remembered_but_secrets_are_not() {
    let set = |p: &mut Snippet<()>| {
        p.ways = Some(vec![("npm", "npm i {a} {b}"), ("bun", "bun add {a} {b}")].into());
        p.blanks = Some(vec![fillin("a"), fillin("b").secret()].into());
        p.flags = Some(vec!["-x"].into());
        p.sync = Some("tool".into());
    };
    let mut hand = Hand::new(&[], set);
    assert_eq!(hand.kit.remember().as_deref(), Some("snippet-tool"));
    hand.go(Deed::Way("bun".into()));
    hand.fill("a", "one");
    hand.fill("b", "hush");
    hand.go(Deed::Flag("-x".into()));
    let kept = hand.kit.save(&hand.mind, &hand.now);
    assert!(!kept.contains("hush"));
    let fresh = Hand::new(&[], set);
    let mut mind = Mind::default();
    assert_eq!(fresh.kit.load(&mut mind, &kept), "bun");
    assert_eq!(mind.snip.fills, [("a".to_string(), "one".to_string())]);
    assert_eq!(mind.snip.flags, [("-x".to_string(), true)]);
    assert_eq!(fresh.kit.load(&mut mind, "gone\u{1d}x\u{1e}y\u{1d}\u{1d}s9"), "");
    assert!(mind.snip.fills.is_empty() && mind.snip.ticks.is_empty());
}

#[test]
fn the_system_is_guessed() {
    let all = names(&["macOS", "Linux", "Windows"]);
    for (platform, name) in [("MacIntel", "macOS"), ("Win32", "Windows"), ("Linux x86_64", "Linux"), ("iPhone", "macOS"), ("", "Linux")] {
        assert_eq!(guess(&all, platform).as_deref(), Some(name));
    }
    assert_eq!(guess(&names(&["npm"]), "MacIntel"), None);
}

#[test]
fn web_calls_are_written_for_each_tool() {
    let mut hand = Hand::new(&[], |p| {
        p.curl = Some(webcall("https://api.example.com/v1/users").query("q", "a b&c").bearer("{token}").json("{\"name\":\"O'Neil\"}"));
        p.blanks = Some(vec![("token", "x'y")].into());
    });
    assert_eq!(hand.copy("").unwrap(), "curl 'https://api.example.com/v1/users?q=a%20b%26c' \\\n  -H 'Authorization: Bearer x'\\''y' \\\n  -H 'Content-Type: application/json' \\\n  --data-raw '{\"name\":\"O'\\''Neil\"}'");
    hand.go(Deed::Way("PowerShell".into()));
    assert_eq!(hand.copy("").unwrap(), "Invoke-RestMethod 'https://api.example.com/v1/users?q=a%20b%26c' `\n  -Method POST `\n  -Headers @{ 'Authorization' = 'Bearer x''y'; 'Content-Type' = 'application/json' } `\n  -Body '{\"name\":\"O''Neil\"}'");
}

#[test]
fn old_uses_still_work() {
    let html = page(|| {
        let command = "cargo add x";
        div![
            snippet!("cargo add otttter-components"), snippet!("npm i", prompt: ">", outline, pill), snippet!({command}), snippet!(command, soft, green), snippet!(format!("a\nb {}", 1)),
            snippet!(code: "ls", nocopy), snippet!("curl x", wrap), snippet!("a", code_class: "text-amber-300", class: "max-w-xs rounded-none"), snippet!("a", badge!("New")), snippet!("a", glass, violet, xs),
        ]
    });
    assert!(html.contains("max-w-xs") && html.contains("rounded-none") && html.contains("text-amber-300"));
    assert_eq!(html.matches("aria-label=\"Copy command\"").count(), 9);
    let plain = bare(&page(|| snippet!("npm i")));
    assert!(plain.len() < 3000, "{} {plain}", plain.len());
}

#[test]
fn a_quiet_snippet_uses_no_hooks() {
    let html = page(|| div![(0..200).map(|at| if at % 2 == 0 { snippet!(format!("a {at}"), nocopy) } else { snippet!("b", kind: "hash", nocopy, soft) }).collect::<Vec<Node>>()]);
    assert_eq!(html.matches("<pre").count(), 200);
    assert!(!html.contains("<button"));
}

#[test]
fn every_kind_and_look_passes_the_page_rules() {
    page(|| {
        div![
            snippet!("npm i x", inline), snippet!("npm i x", inline, nocopy), snippet!("npm i x", inline, swap), snippet!("npm i x", button, orange), snippet!("npm i x", button, soft, burst, tip),
            snippet!("SAVE20", kind: "coupon", badge: "20% off"), snippet!("npm i", terminal, title: "bash", user: "ada@mac", path: "~/app", branch: "main", cursor), snippet!("npm i", hero, beam), snippet!("a\nb", block),
            snippet!("npm i", neon, anywhere), snippet!("npm i", aurora), snippet!("npm i", clay, tip), snippet!("npm i", crystal), snippet!("npm i", holo), snippet!("npm i", matrix), snippet!("npm i", sketch), snippet!("npm i", metal), snippet!("npm i", paper),
            snippet!("9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08", kind: "hash"), snippet!("#f97316", kind: "color"), snippet!("https://example.com/x", kind: "link"),
        ]
    });
    page(|| {
        div![
            snippet!("PORT=1\nAPI_KEY=abc", kind: "env", reveal), snippet!("mysql://a:b@c:1/d", kind: "connection", reveal), snippet!("npm i", loading), snippet!("npm i", disabled), snippet!("npm i", done, good: "Installed"), snippet!("npm i", error: "Not found", onretry: || {}),
            snippet!("npm i", label: "Install", hint: "Needs Node", caption: "Then restart", count: 1204, href: "https://example.com", link: "Docs", copy: "Copy", icon: icons::terminal()),
            snippet!(ways: [("cargo", "cargo add x"), ("npm", "npm i x")], sync: "tool"), snippet!(systems: [("macOS", "brew install x"), ("Windows", "winget install x", "PS>")], remember: "os"),
            snippet!(install: "x", versions: ["2", "1"], flags: [("-v", "More"), cliflag("-q", "Less").on().tip_pair()]), snippet!(convert: "npm run dev"), snippet!("a {b} {c}", blanks: ["b", ("c", "1")]),
            snippet!(steps: [("One", "a", "why"), ("Two", "b", "")]), snippet!(steps: ["a", "b"]), snippet!(cycle: ["npm i", "bun add x"], every: 2), snippet!("a", output: "b\n\nc", exit: 1, open), snippet!("a\nb", lines, select, haptic, sound),
            snippet!(curl: webcall("https://example.com").method("delete")), snippet!("a", onrun: |_| {}, loading: true, output: "x"),
        ]
    });
}

trait Pair {
    fn tip_pair(self) -> (String, String);
}

impl Pair for otttter_components::SnipFlag {
    fn tip_pair(self) -> (String, String) {
        (self.text, self.tip)
    }
}

#[test]
fn links_that_run_code_are_left_out() {
    let html = page(|| div![snippet!("javascript:alert(1)", kind: "link"), snippet!("a", href: "javascript:alert(1)")]);
    assert!(!html.contains("href"));
}

#[test]
fn numbers_of_copies_are_grouped() {
    assert!(page(|| snippet!("a", count: 1204)).contains("1,204"));
}

#[test]
fn the_same_look_shares_one_style_text() {
    let html = page(|| div![snippet!("npm i"), snippet!("cargo add x"), snippet!("ls")]);
    let mut seen: HashMap<&str, usize> = HashMap::new();
    for css in html.split("<style>").skip(1).filter_map(|rest| rest.split("</style>").next()) {
        *seen.entry(css).or_default() += 1;
        assert!(css.len() < 5000, "{}", css.len());
    }
    assert_eq!(seen.len(), 1);
}
