use super::scan::Tongue;
use super::{forms, words};

#[derive(Clone, Copy)]
pub enum Form {
    Plain,
    Code(&'static Tongue),
    Html,
    Css,
    Json,
    Toml,
    Yaml,
    Ini,
    Shell,
    Console,
    Docker,
    Make,
    Nginx,
    Markdown,
    Diff,
    Http,
    Log,
}

pub struct Lang {
    pub name: &'static str,
    pub label: &'static str,
    pub mark: &'static str,
    pub color: &'static str,
    pub also: &'static [&'static str],
    pub files: &'static [&'static str],
    pub form: Form,
}

const fn lang(name: &'static str, label: &'static str, [mark, color]: [&'static str; 2], also: &'static [&'static str], files: &'static [&'static str], form: Form) -> Lang {
    Lang { name, label, mark, color, also, files, form }
}

pub static LANGS: [Lang; 46] = [
    lang("rust", "Rust", ["RS", "#f97316"], &["rs"], &["rs"], Form::Code(&words::RUST)),
    lang("typescript", "TypeScript", ["TS", "#3b82f6"], &["ts", "mts", "cts"], &["ts", "mts", "cts"], Form::Code(&words::TYPED)),
    lang("tsx", "TSX", ["TX", "#38bdf8"], &[], &["tsx"], Form::Code(&words::TYPED_TAGS)),
    lang("javascript", "JavaScript", ["JS", "#eab308"], &["js", "mjs", "cjs", "node"], &["js", "mjs", "cjs"], Form::Code(&words::SCRIPT)),
    lang("jsx", "JSX", ["JX", "#38bdf8"], &["react"], &["jsx"], Form::Code(&words::SCRIPT)),
    lang("html", "HTML", ["<>", "#f97316"], &["htm", "vue", "svelte", "astro", "xhtml"], &["html", "htm", "vue", "svelte", "astro"], Form::Html),
    lang("xml", "XML", ["<>", "#84cc16"], &["svg", "rss", "plist", "xsl"], &["xml", "svg", "rss", "plist", "xsl", "csproj"], Form::Html),
    lang("css", "CSS", ["#", "#8b5cf6"], &["scss", "sass", "less", "postcss", "tailwind"], &["css", "scss", "sass", "less", "pcss"], Form::Css),
    lang("json", "JSON", ["{}", "#f59e0b"], &["jsonc", "json5", "ndjson", "geojson"], &["json", "jsonc", "json5", "ndjson", "webmanifest", "map"], Form::Json),
    lang("toml", "TOML", ["TO", "#a16207"], &[], &["toml", "cargo.lock"], Form::Toml),
    lang("yaml", "YAML", ["YM", "#ef4444"], &["yml"], &["yaml", "yml"], Form::Yaml),
    lang("sql", "SQL", ["SQ", "#0ea5e9"], &["postgres", "postgresql", "mysql", "sqlite", "plsql"], &["sql", "psql"], Form::Code(&words::SQL)),
    lang("python", "Python", ["PY", "#3b82f6"], &["py", "python3"], &["py", "pyi", "pyw"], Form::Code(&words::PYTHON)),
    lang("go", "Go", ["GO", "#06b6d4"], &["golang"], &["go"], Form::Code(&words::GO)),
    lang("java", "Java", ["JV", "#ef4444"], &["groovy"], &["java", "groovy", "gradle"], Form::Code(&words::JAVA)),
    lang("kotlin", "Kotlin", ["KT", "#a855f7"], &["kt", "kts"], &["kt", "kts"], Form::Code(&words::KOTLIN)),
    lang("swift", "Swift", ["SW", "#f97316"], &[], &["swift"], Form::Code(&words::SWIFT)),
    lang("c", "C", ["C", "#64748b"], &["h"], &["c", "h"], Form::Code(&words::C)),
    lang("cpp", "C++", ["C+", "#3b82f6"], &["c++", "cc", "cxx", "hpp", "objc", "arduino"], &["cpp", "cc", "cxx", "hpp", "hh", "ino", "m"], Form::Code(&words::CPP)),
    lang("csharp", "C#", ["C#", "#22c55e"], &["cs", "c#", "dotnet"], &["cs", "csx"], Form::Code(&words::SHARP)),
    lang("php", "PHP", ["PH", "#818cf8"], &[], &["php"], Form::Code(&words::PHP)),
    lang("ruby", "Ruby", ["RB", "#ef4444"], &["rb"], &["rb", "gemfile", "rakefile"], Form::Code(&words::RUBY)),
    lang("elixir", "Elixir", ["EX", "#a855f7"], &["ex", "exs"], &["ex", "exs"], Form::Code(&words::ELIXIR)),
    lang("dart", "Dart", ["DA", "#0ea5e9"], &["flutter"], &["dart"], Form::Code(&words::DART)),
    lang("scala", "Scala", ["SC", "#ef4444"], &[], &["scala", "sc"], Form::Code(&words::SCALA)),
    lang("zig", "Zig", ["ZG", "#f59e0b"], &[], &["zig"], Form::Code(&words::ZIG)),
    lang("lua", "Lua", ["LU", "#6366f1"], &[], &["lua"], Form::Code(&words::LUA)),
    lang("solidity", "Solidity", ["SO", "#64748b"], &["sol"], &["sol"], Form::Code(&words::SOLID)),
    lang("protobuf", "Protobuf", ["PB", "#14b8a6"], &["proto"], &["proto"], Form::Code(&words::PROTO)),
    lang("terraform", "Terraform", ["TF", "#8b5cf6"], &["hcl", "tf"], &["tf", "hcl", "tfvars"], Form::Code(&words::CLOUD)),
    lang("graphql", "GraphQL", ["GQ", "#ec4899"], &["gql"], &["graphql", "gql"], Form::Code(&words::GRAPH)),
    lang("shell", "Shell", [">_", "#22c55e"], &["sh", "bash", "zsh", "fish", "powershell", "ps1", "pwsh", "cmd", "bat"], &["sh", "bash", "zsh", "fish", "ps1", "bat", ".bashrc", ".zshrc"], Form::Shell),
    lang("console", "Console", [">_", "#22c55e"], &["terminal", "shell-session", "shellsession", "term"], &[], Form::Console),
    lang("dockerfile", "Dockerfile", ["DK", "#0ea5e9"], &["docker", "containerfile"], &["dockerfile", "containerfile"], Form::Docker),
    lang("makefile", "Makefile", ["MK", "#64748b"], &["make", "mk"], &["makefile", "mk"], Form::Make),
    lang("nginx", "Nginx", ["NX", "#22c55e"], &[], &["nginx.conf"], Form::Nginx),
    lang("ini", "INI", ["IN", "#64748b"], &["conf", "cfg", "properties"], &["ini", "conf", "cfg", "properties", ".editorconfig", ".gitconfig", ".npmrc"], Form::Ini),
    lang("env", "Env", ["EN", "#eab308"], &["dotenv"], &["env", ".env"], Form::Ini),
    lang("markdown", "Markdown", ["MD", "#64748b"], &["md", "mdx"], &["md", "mdx", "markdown"], Form::Markdown),
    lang("diff", "Diff", ["+-", "#22c55e"], &["patch"], &["diff", "patch"], Form::Diff),
    lang("http", "HTTP", ["HT", "#06b6d4"], &["rest"], &["http", "rest"], Form::Http),
    lang("log", "Log", ["LG", "#64748b"], &["logs"], &["log"], Form::Log),
    lang("ignore", "Ignore", ["IG", "#64748b"], &["gitignore"], &[".gitignore", ".dockerignore", ".npmignore"], Form::Ini),
    lang("text", "Text", ["TX", "#64748b"], &["txt", "plain", "plaintext", "none"], &["txt", "text"], Form::Plain),
    lang("csv", "CSV", ["CS", "#22c55e"], &["tsv"], &["csv", "tsv"], Form::Plain),
    lang("otttter", "otttter", ["OT", "#f97316"], &[], &[], Form::Code(&words::RUST)),
];

pub fn find(name: &str) -> Option<&'static Lang> {
    let name = name.trim();
    LANGS.iter().find(|lang| lang.name.eq_ignore_ascii_case(name) || lang.also.iter().any(|also| also.eq_ignore_ascii_case(name)))
}

pub fn guess(file: &str) -> Option<&'static Lang> {
    let file = file.trim().rsplit(['/', '\\']).next()?.to_ascii_lowercase();
    if file.starts_with(".env") {
        return find("env");
    }
    let end = file.rsplit_once('.').map(|(_, end)| end).filter(|end| !end.is_empty());
    let whole = |lang: &&Lang| lang.files.iter().any(|name| *name == file && (name.contains('.') || name.ends_with("file")));
    LANGS.iter().find(whole).or_else(|| LANGS.iter().find(|lang| end.is_some_and(|end| lang.files.contains(&end)))).or_else(|| find("dockerfile").filter(|_| file.starts_with("dockerfile.")))
}

impl Form {
    pub fn run(self, pen: &mut super::pen::Pen, end: usize, deep: bool) {
        match self {
            Form::Plain => pen.put(super::Ink::Plain, end),
            Form::Code(tongue) if std::ptr::eq(tongue, &words::PHP) && pen.code[pen.at..end].contains("<?") => forms::html(pen, end),
            Form::Code(tongue) => super::scan::run(pen, end, tongue),
            Form::Html => forms::html(pen, end),
            Form::Css => forms::css(pen, end),
            Form::Json => forms::json(pen, end),
            Form::Toml => forms::toml(pen, end),
            Form::Yaml => forms::yaml(pen, end),
            Form::Ini => forms::ini(pen, end),
            Form::Shell => forms::commands(pen, end),
            Form::Console => forms::console(pen, end),
            Form::Docker => forms::docker(pen, end),
            Form::Make => forms::make(pen, end),
            Form::Nginx => forms::nginx(pen, end),
            Form::Markdown => forms::markdown(pen, end, deep),
            Form::Diff => forms::diff(pen, end),
            Form::Http => forms::http(pen, end),
            Form::Log => forms::log(pen, end),
        }
    }
}
