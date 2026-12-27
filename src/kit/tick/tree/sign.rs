use super::moves::ending;
use crate::icons;
use crate::kit::tick::face::art::mix;

const BLUE: &str = "#3b8eea";

const TILES: [(&str, &str, &str); 34] = [
    ("rs", "RS", "#ea580c"),
    ("js mjs cjs", "JS", "#eab308"),
    ("ts mts cts", "TS", "#3178c6"),
    ("py pyi", "PY", "#3b82f6"),
    ("go", "GO", "#0891b2"),
    ("java", "JV", "#dc2626"),
    ("kt kts", "KT", "#8b5cf6"),
    ("swift", "SW", "#f97316"),
    ("c h", "C", "#2563eb"),
    ("cpp cc hpp cxx", "C+", "#1d4ed8"),
    ("cs", "C#", "#7c3aed"),
    ("php", "PH", "#6366f1"),
    ("rb", "RB", "#dc2626"),
    ("ex exs", "EX", "#9333ea"),
    ("lua", "LU", "#4338ca"),
    ("dart", "DA", "#0284c7"),
    ("vue", "V", "#10b981"),
    ("svelte", "S", "#f43f5e"),
    ("zig", "ZG", "#d97706"),
    ("scala", "SC", "#dc2626"),
    ("r", "R", "#2563eb"),
    ("wasm wat", "WA", "#654ff0"),
    ("pdf", "PDF", "#dc2626"),
    ("doc docx odt pages", "W", "#2563eb"),
    ("ppt pptx key", "P", "#ea580c"),
    ("ttf otf woff woff2", "Aa", "#db2777"),
    ("psd", "PS", "#0284c7"),
    ("ai", "AI", "#d97706"),
    ("fig", "FG", "#a855f7"),
    ("graphql gql", "GQ", "#db2777"),
    ("tf", "TF", "#7c3aed"),
    ("sol", "SO", "#57534e"),
    ("exe msi", "EX", "#0284c7"),
    ("dmg pkg app", "MA", "#57534e"),
];

const BRACES: &str = "<path d=\"M6.2 2.8c-1.6 0-2 .7-2 2v1.4c0 1-.5 1.8-1.6 1.8 1.1 0 1.6.8 1.6 1.8v1.4c0 1.3.4 2 2 2M9.8 2.8c1.6 0 2 .7 2 2v1.4c0 1 .5 1.8 1.6 1.8-1.1 0-1.6.8-1.6 1.8v1.4c0 1.3-.4 2-2 2\"/>";
const ANGLES: &str = "<path d=\"M5.4 4.6L2.2 8l3.2 3.4M10.6 4.6L13.8 8l-3.2 3.4M9.1 3.4L6.9 12.6\"/>";
const HASH: &str = "<path d=\"M6.4 2.6L5 13.4M11 2.6L9.6 13.4M3 5.8h10.6M2.4 10.2H13\"/>";
const ATOM: &str = "<ellipse cx=\"8\" cy=\"8\" rx=\"6.2\" ry=\"2.4\"/><ellipse cx=\"8\" cy=\"8\" rx=\"6.2\" ry=\"2.4\" transform=\"rotate(60 8 8)\"/><ellipse cx=\"8\" cy=\"8\" rx=\"6.2\" ry=\"2.4\" transform=\"rotate(120 8 8)\"/><circle cx=\"8\" cy=\"8\" r=\".9\" fill=\"currentColor\"/>";
const MARK: &str = "<rect x=\"1.4\" y=\"3.4\" width=\"13.2\" height=\"9.2\" rx=\"1.8\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M4 10V6.2l1.8 2 1.8-2V10M11.2 6.2V10M9.7 8.6l1.5 1.5 1.5-1.5\"/>";
const KNOBS: &str = "<path d=\"M2.4 4.6h5.2M11.4 4.6h2.2M2.4 11.4h2.2M8.4 11.4h5.2\"/><circle cx=\"9.5\" cy=\"4.6\" r=\"1.8\" fill=\"currentColor\" fill-opacity=\".2\"/><circle cx=\"6.5\" cy=\"11.4\" r=\"1.8\" fill=\"currentColor\" fill-opacity=\".2\"/>";
const PICTURE: &str = "<rect x=\"1.8\" y=\"2.6\" width=\"12.4\" height=\"10.8\" rx=\"2\" fill=\"currentColor\" fill-opacity=\".14\"/><circle cx=\"5.4\" cy=\"6\" r=\"1.2\"/><path d=\"M2.4 12l3.4-3.2 2 1.8 2.8-3 3.2 3.2\"/>";
const FILM: &str = "<rect x=\"1.8\" y=\"3\" width=\"12.4\" height=\"10\" rx=\"2\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M6.7 5.9v4.2L10.2 8z\" fill=\"currentColor\"/>";
const NOTE: &str = "<path d=\"M6 11.8V3.8l7-1.4v8\"/><circle cx=\"4.4\" cy=\"11.8\" r=\"1.7\" fill=\"currentColor\" fill-opacity=\".25\"/><circle cx=\"11.4\" cy=\"10.4\" r=\"1.7\" fill=\"currentColor\" fill-opacity=\".25\"/>";
const DRUM: &str = "<path d=\"M2.8 4v8c0 1.1 2.3 2 5.2 2s5.2-.9 5.2-2V4\" fill=\"currentColor\" fill-opacity=\".14\"/><ellipse cx=\"8\" cy=\"4\" rx=\"5.2\" ry=\"2\"/><path d=\"M2.8 8c0 1.1 2.3 2 5.2 2s5.2-.9 5.2-2\"/>";
const GRID: &str = "<rect x=\"2\" y=\"2.6\" width=\"12\" height=\"10.8\" rx=\"1.8\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M2 6.4h12M2 9.9h12M6.4 6.4v7\"/>";
const ZIP: &str = "<path d=\"M3.4 1.9h6.2l3 3v8a1.3 1.3 0 0 1-1.3 1.3H3.4z\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M7 2v1.4M7 5v1.4M7 8v1.2M6 10.2h2v2H6z\"/>";
const LOCK: &str = "<rect x=\"3\" y=\"7\" width=\"10\" height=\"6.8\" rx=\"1.7\" fill=\"currentColor\" fill-opacity=\".18\"/><path d=\"M5.2 7V5.2a2.8 2.8 0 0 1 5.6 0V7\"/>";
const PROMPT: &str = "<rect x=\"1.6\" y=\"2.6\" width=\"12.8\" height=\"10.8\" rx=\"2.2\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M4.4 6l2.2 2-2.2 2M8.4 10.4h3\"/>";
const PAGE: &str = "<path d=\"M3.2 3.2a1.4 1.4 0 0 1 1.4-1.4h4.6l3.6 3.6v7.4a1.4 1.4 0 0 1-1.4 1.4H4.6a1.4 1.4 0 0 1-1.4-1.4z\" fill=\"currentColor\" fill-opacity=\".1\"/><path d=\"M9.2 1.8v3.6h3.6\"/>";
const LINES: &str = "<path d=\"M5.6 8.2h4.8M5.6 10.8h3.2\"/>";
const BRANCH: &str = "<path d=\"M8.9 1.7l5.4 5.4a1.3 1.3 0 0 1 0 1.8l-5.4 5.4a1.3 1.3 0 0 1-1.8 0L1.7 8.9a1.3 1.3 0 0 1 0-1.8l5.4-5.4a1.3 1.3 0 0 1 1.8 0z\" fill=\"currentColor\" fill-opacity=\".16\"/><path d=\"M6.9 5.2v5.6M7 6.6c.4 1.4 2.6.8 2.8 2.2\"/>";
const CRATE: &str = "<path d=\"M8 1.6l5.6 3v6.8L8 14.4l-5.6-3V4.600z\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M2.6 4.700L8 7.6l5.4-2.900M8 7.6v6.600\"/>";
const WHALE: &str = "<path d=\"M1.6 8.400h11c1.600 0 1.800-1 2-1.600-.2 4-2.600 6.200-6.600 6.200-3.600 0-6-1.400-6.400-4.600z\" fill=\"currentColor\" fill-opacity=\".22\"/><path d=\"M3.400 6h1.800v1.800H3.400zM6 6h1.800v1.800H6zM8.600 6h1.800v1.800H8.600zM6 3.400h1.800v1.800H6z\"/>";
const BOOK: &str = "<path d=\"M8 4.200C6.600 3 4.400 2.800 2 3v9.400c2.400-.2 4.600 0 6 1.200 1.400-1.200 3.600-1.400 6-1.200V3c-2.400-.2-4.600 0-6 1.200z\" fill=\"currentColor\" fill-opacity=\".14\"/><path d=\"M8 4.200v9.400\"/>";
const SEAL: &str = "<circle cx=\"8\" cy=\"6.200\" r=\"4.200\" fill=\"currentColor\" fill-opacity=\".16\"/><path d=\"M6.400 6.300l1.200 1.200 2.200-2.400M5.600 9.800L4.600 14 8 12.400 11.400 14l-1-4.200\"/>";
const GEAR: &str = "<circle cx=\"8\" cy=\"8\" r=\"2.200\"/><path d=\"M8 1.800v2M8 12.200v2M1.800 8h2M12.200 8h2M3.600 3.600L5 5M11 11l1.400 1.400M3.600 12.400L5 11M11 5l1.400-1.400\"/>";
const KEY: &str = "<circle cx=\"5.400\" cy=\"10.600\" r=\"3\" fill=\"currentColor\" fill-opacity=\".18\"/><path d=\"M7.600 8.400L13.200 2.800M11 5l1.800 1.800\"/>";

const DRAWN: [(&str, &str, &str); 20] = [
    ("jsx tsx", ATOM, "#06b6d4"),
    ("json jsonc json5 webmanifest", BRACES, "#ca8a04"),
    ("html htm xml", ANGLES, "#ea580c"),
    ("css scss sass less pcss", HASH, "#0ea5e9"),
    ("md mdx markdown", MARK, "#0284c7"),
    ("toml yaml yml ini conf cfg properties", KNOBS, "#78716c"),
    ("env", KEY, "#ca8a04"),
    ("png jpg jpeg gif webp avif bmp ico heic tiff", PICTURE, "#10b981"),
    ("svg", PICTURE, "#f59e0b"),
    ("mp4 mov webm mkv avi m4v", FILM, "#e11d48"),
    ("mp3 wav ogg flac m4a aac", NOTE, "#d946ef"),
    ("sql db sqlite sqlite3 parquet", DRUM, "#0891b2"),
    ("csv xls xlsx ods tsv numbers", GRID, "#16a34a"),
    ("zip tar gz tgz rar 7z bz2 xz crate", ZIP, "#b45309"),
    ("lock", LOCK, "#a8a29e"),
    ("sh bash zsh fish ps1 bat cmd", PROMPT, "#16a34a"),
    ("pem crt cer pub", KEY, "#ca8a04"),
    ("map min", ANGLES, "#a8a29e"),
    ("epub mobi", BOOK, "#8b5cf6"),
    ("vcard vcf ics", GRID, "#e11d48"),
];

const NAMED: [(&str, &str, &str); 12] = [
    ("cargo.toml", CRATE, "#ea580c"),
    ("package.json", CRATE, "#16a34a"),
    ("otttter.toml", GEAR, "#ea580c"),
    ("dockerfile", WHALE, "#0ea5e9"),
    ("docker-compose.yml", WHALE, "#0ea5e9"),
    ("makefile", GEAR, "#78716c"),
    ("justfile", GEAR, "#78716c"),
    ("readme.md", BOOK, "#0284c7"),
    ("license", SEAL, "#ca8a04"),
    ("license.md", SEAL, "#ca8a04"),
    (".gitignore", BRANCH, "#f4511e"),
    (".gitattributes", BRANCH, "#f4511e"),
];

const KNOWN: [(&str, &str, &str); 15] = [
    ("src source app lib crates packages", "<path d=\"M6.600 8.200L5.200 9.700l1.400 1.500M9.400 8.200l1.400 1.500-1.400 1.500\"/>", "#0ea5e9"),
    ("test tests spec __tests__ check e2e", "<path d=\"M6 9.800l1.500 1.500L10.300 8.300\"/>", "#10b981"),
    ("public static www dist build out target", "<circle cx=\"8\" cy=\"9.700\" r=\"2\"/><path d=\"M6 9.700h4\"/>", "#f59e0b"),
    ("docs doc guides content posts blog", "<path d=\"M6 8.400h4M6 9.900h4M6 11.400h2.400\"/>", "#6366f1"),
    ("components kit ui widgets blocks", "<path d=\"M6 8h1.700v1.700H6zM8.600 8h1.700v1.700H8.600zM7.300 10.300H9V12H7.300z\"/>", "#8b5cf6"),
    ("images img pictures photos art assets icons media", "<path d=\"M5.600 11.600l1.800-2 1.200 1.200 1-1 1.200 1.800z\"/>", "#14b8a6"),
    ("styles css theme themes", "<path d=\"M8 7.800c1.200 1.300 1.700 2 1.700 2.700a1.700 1.700 0 0 1-3.400 0c0-.7.500-1.400 1.700-2.700z\"/>", "#0ea5e9"),
    ("node_modules vendor deps", "<path d=\"M8 7.700l2 1.100v2.200l-2 1.100-2-1.100V8.800z\"/>", "#84cc16"),
    ("api server functions routes backend", "<path d=\"M8.700 7.600L6.600 10h2.600l-1.900 2.200\"/>", "#f97316"),
    (".git .github git", "<path d=\"M7 8v3.600M7 9.400c1.800 0 2 0 2-1.200\"/>", "#f4511e"),
    ("config settings .vscode .config .cargo", "<circle cx=\"8\" cy=\"9.800\" r=\"1.300\"/><path d=\"M8 7.700v.8M8 11.100v.8M5.900 9.800h.8M9.300 9.800h.8\"/>", "#78716c"),
    ("hooks scripts bin commands tools", "<path d=\"M6 8.500l1.400 1.300L6 11.100M8.500 11.400h1.700\"/>", "#22c55e"),
    ("auth security secrets private", "<path d=\"M6.400 9.700h3.200v2.200H6.400zM7 9.700v-.8a1 1 0 0 1 2 0v.8\"/>", "#eab308"),
    ("data db database models migrations", "<ellipse cx=\"8\" cy=\"8.600\" rx=\"1.900\" ry=\".8\"/><path d=\"M6.100 8.600v2.600c0 .5.800.8 1.900.8s1.900-.3 1.900-.8V8.600\"/>", "#06b6d4"),
    ("users team people members", "<circle cx=\"8\" cy=\"8.800\" r=\"1.100\"/><path d=\"M6.200 12c.2-1.200.8-1.700 1.800-1.700s1.600.5 1.800 1.700\"/>", "#ec4899"),
];

fn has(list: &str, word: &str) -> bool {
    list.split(' ').any(|one| one == word)
}

fn stroked(color: &str, inner: &str) -> String {
    format!("<svg viewBox=\"0 0 16 16\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1.25\" stroke-linecap=\"round\" stroke-linejoin=\"round\" aria-hidden=\"true\">{}</svg>", inner.replace("currentColor", color))
}

pub fn drawing(paths: &str) -> String {
    stroked("currentColor", paths)
}

pub fn file(name: &str) -> (String, Option<&'static str>) {
    let low = name.to_lowercase();
    if let Some((_, paths, color)) = NAMED.iter().find(|(known, ..)| *known == low) {
        return (stroked(color, paths), None);
    }
    let end = if low == ".env" || low.starts_with(".env.") { "env" } else { ending(&low) };
    if let Some((_, letters, color)) = TILES.iter().find(|(list, ..)| has(list, end)) {
        return (format!("<svg viewBox=\"0 0 16 16\" fill=\"{color}\" aria-hidden=\"true\"><rect x=\"1\" y=\"1\" width=\"14\" height=\"14\" rx=\"3.8\"/></svg>"), Some(letters));
    }
    let drawn = match DRAWN.iter().find(|(list, ..)| has(list, end)) {
        Some((_, paths, color)) => stroked(color, paths),
        None => stroked("#a8a29e", &format!("{PAGE}{}", if ["txt", "log", "text", "rtf"].contains(&end) { LINES } else { "" })),
    };
    (drawn, None)
}

pub fn folder(name: &str, hue: Option<&str>) -> String {
    let low = name.to_lowercase();
    let known = KNOWN.iter().find(|(list, ..)| has(list, &low));
    let color = hue.or(known.map(|(.., color)| *color)).unwrap_or(BLUE);
    let (dark, bright) = (mix(color, "#000000", 0.18), mix(color, "#ffffff", 0.16));
    let glyph = known.map_or("", |(_, paths, _)| paths);
    format!("<svg viewBox=\"0 0 16 16\" fill=\"{bright}\" aria-hidden=\"true\"><path fill=\"{dark}\" d=\"M1.500 4.100a1.700 1.700 0 0 1 1.700-1.700h2.600c.5 0 .9.200 1.200.550l.8.950h5a1.700 1.700 0 0 1 1.700 1.700v6.200a1.700 1.700 0 0 1-1.700 1.700H3.200a1.700 1.700 0 0 1-1.700-1.700z\"/><g class=\"ot-tv-front\"><path d=\"M1.500 7.300a1.200 1.200 0 0 1 1.200-1.200h10.600a1.200 1.200 0 0 1 1.200 1.200v4.500a1.700 1.700 0 0 1-1.700 1.700H3.200a1.700 1.700 0 0 1-1.700-1.700z\"/><g class=\"ot-tv-glyph\">{glyph}</g></g></svg>")
}

pub fn quiet(name: &str) -> String {
    let end = ending(name).to_lowercase();
    let is = |list: &str| has(list, &end);
    let code = TILES[..22].iter().any(|(list, ..)| has(list, &end)) || is("jsx tsx html htm xml css scss sass less graphql gql");
    let picked = if end.is_empty() {
        icons::file()
    } else if code {
        icons::file_code()
    } else if is("json jsonc") {
        icons::file_braces()
    } else if is("toml yaml yml ini conf cfg env") {
        icons::file_cog()
    } else if is("md mdx txt log pdf doc docx rtf") {
        icons::file_text()
    } else if is("png jpg jpeg gif webp avif svg ico bmp heic") {
        icons::file_image()
    } else if is("mp4 mov webm mkv avi") {
        icons::file_play()
    } else if is("mp3 wav ogg flac m4a") {
        icons::file_music()
    } else if is("csv xls xlsx ods") {
        icons::file_spreadsheet()
    } else if is("zip tar gz tgz rar 7z") {
        icons::file_archive()
    } else if is("sh bash zsh ps1 bat") {
        icons::file_terminal()
    } else if is("lock pem key crt") {
        icons::file_lock()
    } else {
        icons::file()
    };
    picked.to_string()
}
