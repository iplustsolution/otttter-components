use super::quote::{word, Tongue};

pub const SCRIPT: [&str; 5] = ["npm", "pnpm", "yarn", "bun", "deno"];
const GROUPS: [(&str, &[&str]); 8] = [
    ("js", &SCRIPT),
    ("rust", &["cargo", "cargo install"]),
    ("python", &["pip", "uv", "poetry"]),
    ("mac", &["brew"]),
    ("linux", &["apt", "dnf", "pacman", "apk"]),
    ("windows", &["winget", "scoop", "choco"]),
    ("system", &["brew", "apt", "winget"]),
    ("docker", &["docker"]),
];

struct Tool {
    name: &'static str,
    add: &'static str,
    dev: &'static str,
    global: &'static str,
    pin: &'static str,
}

const fn tool(name: &'static str, add: &'static str, dev: &'static str, global: &'static str, pin: &'static str) -> Tool {
    Tool { name, add, dev, global, pin }
}

const TOOLS: [Tool; 24] = [
    tool("npm", "npm install", "npm install -D", "npm install -g", "@"),
    tool("pnpm", "pnpm add", "pnpm add -D", "pnpm add -g", "@"),
    tool("yarn", "yarn add", "yarn add -D", "yarn global add", "@"),
    tool("bun", "bun add", "bun add -d", "bun add -g", "@"),
    tool("deno", "deno add", "deno add --dev", "deno install -g", "@"),
    tool("cargo", "cargo add", "cargo add --dev", "cargo install", "@"),
    tool("cargo install", "cargo install", "cargo install", "cargo install", "@"),
    tool("cargo binstall", "cargo binstall", "cargo binstall", "cargo binstall", "@"),
    tool("pip", "pip install", "pip install", "pipx install", "=="),
    tool("uv", "uv add", "uv add --dev", "uv tool install", "=="),
    tool("poetry", "poetry add", "poetry add --group dev", "pipx install", "@"),
    tool("brew", "brew install", "brew install", "brew install", "@"),
    tool("apt", "sudo apt install", "sudo apt install", "sudo apt install", "="),
    tool("dnf", "sudo dnf install", "sudo dnf install", "sudo dnf install", "-"),
    tool("pacman", "sudo pacman -S", "sudo pacman -S", "sudo pacman -S", "="),
    tool("apk", "apk add", "apk add", "apk add", "="),
    tool("winget", "winget install", "winget install", "winget install", " --version "),
    tool("scoop", "scoop install", "scoop install", "scoop install", "@"),
    tool("choco", "choco install", "choco install", "choco install", " --version "),
    tool("docker", "docker pull", "docker pull", "docker pull", ":"),
    tool("go", "go get", "go get", "go install", "@"),
    tool("gem", "gem install", "gem install", "gem install", " -v "),
    tool("composer", "composer require", "composer require --dev", "composer global require", ":"),
    tool("snap", "sudo snap install", "sudo snap install", "sudo snap install", " --channel="),
];

pub fn chosen(names: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for name in names.iter().flat_map(|name| name.split(',')).map(str::trim).filter(|name| !name.is_empty()) {
        let group = GROUPS.iter().find(|(known, _)| *known == name).map(|(_, all)| all.to_vec()).unwrap_or_else(|| vec![name]);
        for one in group {
            if !out.iter().any(|have| have == one) {
                out.push(one.into());
            }
        }
    }
    out
}

pub fn packages(names: &[String]) -> Vec<String> {
    let odd = |text: &str| text.contains(['\'', '"', '$', '`', '\\', ';', '|', '&', '<', '>', '(', ')', '*', '?', '!', '#', '\n']);
    match names {
        [one] if !odd(one) => one.split_whitespace().map(String::from).collect(),
        _ => names.iter().map(|name| name.trim().to_string()).filter(|name| !name.is_empty()).collect(),
    }
}

fn apart(name: &str) -> (&str, Option<&str>) {
    match name.char_indices().skip(1).find(|(_, c)| *c == '@') {
        Some((at, _)) if at + 1 < name.len() => (&name[..at], Some(&name[at + 1..])),
        _ => (name, None),
    }
}

fn token(text: &str, tongue: Tongue) -> String {
    let slot = |text: &str| text.starts_with('{') && text.ends_with('}') && text[1..text.len() - 1].chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    match text.find('{') {
        Some(at) if slot(&text[at..]) => if at == 0 { text.into() } else { word(&text[..at], tongue) + &text[at..] },
        _ => word(text, tongue),
    }
}

pub fn install(name: &str, packages: &[String], version: Option<&str>, dev: bool, global: bool) -> Option<String> {
    let tool = TOOLS.iter().find(|tool| tool.name == name)?;
    let base = if global { tool.global } else if dev { tool.dev } else { tool.add };
    let pin = if base.starts_with("pipx") { "==" } else { tool.pin };
    let alone = packages.len() == 1;
    let windows = matches!(name, "winget" | "scoop" | "choco");
    let mut out = String::from(base);
    for package in packages {
        let (id, own) = apart(package);
        let version = own.or(if alone { version } else { None }).map(str::trim).filter(|version| !version.is_empty());
        let id = match name {
            "deno" if !id.contains(':') => format!("npm:{id}"),
            _ => id.into(),
        };
        let version = match (name, base, version) {
            ("go", "go install", None) => Some("latest"),
            (_, _, version) => version,
        };
        let tongue = if windows { Tongue::Power } else { Tongue::Posix };
        out.push(' ');
        out.push_str(&match version {
            None => token(&id, tongue),
            Some(version) if pin.starts_with(' ') => format!("{}{pin}{}", token(&id, tongue), token(version, tongue)),
            Some(version) => token(&format!("{id}{pin}{version}"), tongue),
        });
    }
    Some(out)
}

fn split(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let (mut now, mut quote, mut skip) = (String::new(), None, false);
    for c in line.chars() {
        match (quote, c) {
            _ if skip => skip = false,
            (Some('\''), '\\') => {}
            (_, '\\') => skip = true,
            (Some(open), c) if open == c => quote = None,
            (None, '\'' | '"') => quote = Some(c),
            (None, c) if c.is_whitespace() => {
                if !now.is_empty() {
                    out.push(std::mem::take(&mut now));
                }
                continue;
            }
            _ => {}
        }
        now.push(c);
    }
    if !now.is_empty() {
        out.push(now);
    }
    out
}

fn joined(head: &str, rest: &[String]) -> String {
    let mut out = String::from(head);
    for part in rest.iter().filter(|part| !part.is_empty()) {
        out.push(' ');
        out.push_str(part);
    }
    out
}

fn adding(name: &str, args: &[String], removing: bool) -> String {
    let has = |all: &[&str]| args.iter().any(|arg| all.contains(&arg.as_str()));
    let (dev, global) = (has(&["-D", "--save-dev", "--dev"]), has(&["-g", "--global"]));
    let (exact, optional, peer) = (has(&["-E", "--save-exact"]), has(&["-O", "--save-optional"]), has(&["--save-peer"]));
    let known = ["-D", "--save-dev", "--dev", "-g", "--global", "-E", "--save-exact", "-O", "--save-optional", "--save-peer", "-S", "--save", "-P", "--save-prod"];
    let rest: Vec<String> = args.iter().filter(|arg| !known.contains(&arg.as_str())).cloned().collect();
    let rest: Vec<String> = if name == "deno" { rest.into_iter().map(|one| if one.starts_with(['-', '{', '\'', '"']) || one.contains(':') { one } else { format!("npm:{one}") }).collect() } else { rest };
    if removing {
        let head = match (name, global) {
            ("pnpm", true) => "pnpm remove -g",
            ("pnpm", _) => "pnpm remove",
            ("yarn", true) => "yarn global remove",
            ("yarn", _) => "yarn remove",
            ("bun", true) => "bun remove -g",
            ("bun", _) => "bun remove",
            ("deno", true) => "deno uninstall -g",
            _ => "deno remove",
        };
        return joined(head, &rest);
    }
    let Some(tool) = TOOLS.iter().find(|tool| tool.name == name) else { return joined(name, &rest) };
    let mut head = String::from(if global { tool.global } else if dev { tool.dev } else { tool.add });
    if exact && name != "deno" {
        head.push_str(if name == "bun" { " --exact" } else { " -E" });
    }
    if optional && name != "deno" {
        head.push_str(if name == "bun" { " --optional" } else { " -O" });
    }
    if peer && name != "deno" {
        head.push_str(if name == "bun" { " --peer" } else if name == "yarn" { " -P" } else { " --save-peer" });
    }
    joined(&head, &rest)
}

fn running(name: &str, script: &str, args: &[String]) -> String {
    let args: Vec<String> = args.iter().filter(|arg| *arg != "--").cloned().collect();
    let head = match name {
        "yarn" => format!("yarn {script}"),
        "deno" => format!("deno task {script}"),
        _ => format!("{name} run {script}"),
    };
    joined(&head, &args)
}

fn one(name: &str, line: &str) -> Option<String> {
    let words = split(line);
    let first = words.first()?.as_str();
    let rest = words.get(1..).unwrap_or_default();
    let exec = |rest: &[String]| {
        let rest: Vec<String> = rest.iter().filter(|arg| !matches!(arg.as_str(), "-y" | "--yes" | "--")).cloned().collect();
        match name {
            "pnpm" => joined("pnpm dlx", &rest),
            "yarn" => joined("yarn dlx", &rest),
            "bun" => joined("bunx", &rest),
            _ => {
                let mut rest = rest;
                if let Some(tool) = rest.first_mut().filter(|tool| !tool.contains(':')) {
                    *tool = format!("npm:{tool}");
                }
                joined("deno run -A", &rest)
            }
        }
    };
    if first == "npx" {
        return Some(exec(rest));
    }
    if first != "npm" {
        return Some(line.trim().into());
    }
    let Some(verb) = rest.first() else { return Some(name.into()) };
    let args = &rest[1..];
    let bare = args.iter().all(|arg| arg.starts_with('-'));
    Some(match verb.as_str() {
        "ci" => match name {
            "pnpm" => "pnpm install --frozen-lockfile".into(),
            "yarn" => "yarn install --frozen-lockfile".into(),
            "bun" => "bun install --frozen-lockfile".into(),
            _ => "deno install --frozen".into(),
        },
        "install" | "i" | "add" if bare => joined(&format!("{name} install"), args),
        "install" | "i" | "add" => adding(name, args, false),
        "uninstall" | "remove" | "rm" | "un" => adding(name, args, true),
        "update" | "up" | "upgrade" => match name {
            "yarn" => joined("yarn upgrade", args),
            "deno" => joined("deno outdated --update", args),
            _ => joined(&format!("{name} update"), args),
        },
        "run" | "run-script" => running(name, args.first()?, &args[1..]),
        "start" | "test" | "stop" => running(name, verb, args),
        "exec" | "x" => exec(args),
        "create" | "init" if !bare => {
            let args: Vec<String> = args.iter().filter(|arg| *arg != "--").cloned().collect();
            match name {
                "deno" => joined("deno init --npm", &args),
                _ => {
                    let mut args = args;
                    if let (Some(tool), "yarn") = (args.first_mut(), name) {
                        *tool = tool.trim_end_matches("@latest").into();
                    }
                    joined(&format!("{name} create"), &args)
                }
            }
        }
        "init" => joined(&format!("{name} init"), args),
        "outdated" | "publish" | "link" | "login" if name != "deno" => joined(&format!("{name} {verb}"), args),
        _ => return None,
    })
}

pub fn convert(name: &str, code: &str) -> Option<String> {
    if name == "npm" {
        return Some(code.into());
    }
    if !SCRIPT.contains(&name) {
        return None;
    }
    let lines = code.lines().map(|line| {
        if line.trim_start().starts_with('#') || line.trim().is_empty() {
            return Some(line.to_string());
        }
        let parts = line.split(" && ").map(|part| one(name, part)).collect::<Option<Vec<_>>>()?;
        Some(parts.join(" && "))
    });
    Some(lines.collect::<Option<Vec<_>>>()?.join("\n"))
}
