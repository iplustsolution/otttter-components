use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

fn sources(folder: &Path, out: &mut String) {
    let mut files: Vec<PathBuf> = fs::read_dir(folder).expect("the source folder").map(|entry| entry.expect("an entry").path()).collect();
    files.sort();
    for file in files {
        if file.is_dir() {
            sources(&file, out);
        } else if file.extension().is_some_and(|extension| extension == "rs") {
            out.push_str(&fs::read_to_string(&file).expect("a source file"));
        }
    }
}

fn package() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn declared() -> Vec<(String, Vec<String>)> {
    let manifest = fs::read_to_string(package().join("Cargo.toml")).expect("the manifest");
    let table = manifest.split("[package.metadata.otttter.live]\n").nth(1).expect("the table of live components");
    let table = table.split("\n[").next().unwrap_or(table);
    table.lines().filter_map(|line| line.split_once(" = ")).map(|(name, said)| (name.to_string(), said.split('"').skip(1).step_by(2).map(String::from).collect())).collect()
}

#[test]
fn what_is_said_to_need_the_browser_exists() {
    let mut text = String::new();
    sources(&package().join("src"), &mut text);
    let words: HashSet<&str> = text.split(|c: char| !(c.is_alphanumeric() || c == '_')).collect();
    let declared = declared();
    assert!(declared.len() > 60, "{}", declared.len());
    for (name, settings) in &declared {
        assert!(text.contains(&format!("#[macro_export]\nmacro_rules! {name} {{")), "there is no component `{name}`");
        for setting in settings {
            assert!(words.contains(setting.as_str()), "`{name}` has no setting `{setting}`");
        }
    }
}

#[test]
fn every_component_that_needs_the_browser_is_named_once() {
    let declared = declared();
    let names: HashSet<&String> = declared.iter().map(|(name, _)| name).collect();
    assert_eq!(names.len(), declared.len());
    for name in ["password", "copybtn", "upload", "result", "empty"] {
        assert!(declared.iter().any(|(known, _)| known == name), "{name}");
    }
    for name in ["accordion", "bento", "divider", "gradient", "skeleton"] {
        assert!(!declared.iter().any(|(known, _)| known == name), "`{name}` works without the browser");
    }
}
