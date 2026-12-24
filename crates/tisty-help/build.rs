use std::fmt::Write as _;
use std::path::{Path, PathBuf};

struct Listed {
    page: String,
    label: String,
    section: String,
}

fn linked(raw: &str) -> (String, String) {
    let (label, target) = raw.split_once('|').unwrap_or((raw, raw));
    let page = target
        .split('#')
        .next()
        .unwrap_or(target)
        .trim()
        .replace(' ', "-");
    (label.trim().to_string(), page)
}

// One block per language in the sidebar, named as the language names itself in `locales/<code>/meta.json`,
// and one home link per block in the same order.
fn sidebar(text: &str) -> (Vec<String>, Vec<(String, Vec<Listed>)>) {
    let homes: Vec<String> = text
        .lines()
        .next()
        .unwrap_or_default()
        .split("[[")
        .skip(1)
        .filter_map(|one| one.split_once("]]"))
        .map(|(raw, _)| linked(raw).1)
        .collect();
    let mut blocks: Vec<(String, Vec<Listed>)> = Vec::new();
    for block in text.split("<summary>").skip(1) {
        let name = block
            .lines()
            .next()
            .unwrap_or_default()
            .replace("<strong>", "")
            .replace("</strong>", "")
            .replace("</summary>", "")
            .trim()
            .to_string();
        let mut list = Vec::new();
        let mut section = String::new();
        for line in block.lines().skip(1) {
            let line = line.trim_end();
            if let Some(head) = line
                .strip_prefix("**")
                .and_then(|rest| rest.strip_suffix("**"))
            {
                section = head.to_string();
            } else if let Some(raw) = line
                .strip_prefix("- [[")
                .and_then(|rest| rest.split_once("]]"))
                .map(|(raw, _)| raw)
            {
                let (label, page) = linked(raw);
                list.push(Listed {
                    page,
                    label,
                    section: section.clone(),
                });
            }
        }
        blocks.push((name, list));
    }
    assert_eq!(
        homes.len(),
        blocks.len(),
        "docs/help/_Sidebar.md names a different number of homes and languages"
    );
    for (_, list) in &blocks {
        assert_eq!(
            list.len(),
            blocks[0].1.len(),
            "docs/help/_Sidebar.md lists a different number of pages in each language"
        );
    }
    (homes, blocks)
}

// The code of the language that calls itself `name`.
fn code_of(locales: &Path, name: &str) -> String {
    for one in std::fs::read_dir(locales).into_iter().flatten().flatten() {
        let Ok(meta) = std::fs::read_to_string(one.path().join("meta.json")) else {
            continue;
        };
        let meta: serde_json::Value = serde_json::from_str(&meta).unwrap_or_default();
        if meta["name"].as_str() == Some(name) {
            return one.file_name().to_string_lossy().to_string();
        }
    }
    panic!(
        "docs/help/_Sidebar.md names the language {name:?}, which no locales/<code>/meta.json does"
    );
}

fn entry(out: &mut String, help: &Path, home: &str, one: Option<&Listed>, order: usize) {
    let page = one.map_or(home, |one| one.page.as_str());
    let file = help.join(format!("{page}.md"));
    assert!(
        file.is_file(),
        "docs/help/_Sidebar.md names {page}, which has no page"
    );
    let _ = writeln!(
        out,
        "    Page {{ page: {page:?}, label: {:?}, section: {:?}, order: {order}, body: include_str!({:?}) }},",
        one.map_or("", |one| one.label.as_str()),
        one.map_or("", |one| one.section.as_str()),
        file.display().to_string(),
    );
}

const OURS: &str = "https://raw.githubusercontent.com/rgment-dev/Tisty/main/";

fn weighed(out: &mut String, help: &Path) {
    let root = help.join("../..");
    let mut found: Vec<(String, u64)> = Vec::new();
    for entry in std::fs::read_dir(help).into_iter().flatten().flatten() {
        let text = std::fs::read_to_string(entry.path()).unwrap_or_default();
        for piece in text.split(OURS).skip(1) {
            let path: String = piece
                .chars()
                .take_while(|one| !matches!(one, '"' | ')' | ' ' | '\''))
                .collect();
            let file = root.join(&path);
            println!("cargo::rerun-if-changed={}", file.display());
            if let Ok(meta) = std::fs::metadata(&file) {
                found.push((format!("{OURS}{path}"), meta.len()));
            }
        }
    }
    found.sort();
    found.dedup();
    let _ = writeln!(out, "pub static WEIGHS: &[(&str, u64)] = &[");
    for (url, bytes) in found {
        let _ = writeln!(out, "    ({url:?}, {bytes}),");
    }
    let _ = writeln!(out, "];");
}

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let help = manifest.join("../../docs/help");
    let locales = manifest.join("../../locales");
    println!("cargo::rerun-if-changed={}", help.display());
    println!("cargo::rerun-if-changed={}", locales.display());
    let text = std::fs::read_to_string(help.join("_Sidebar.md"))
        .unwrap_or_else(|why| panic!("docs/help/_Sidebar.md: {why}"));
    let (homes, blocks) = sidebar(&text);
    let mut tongues: Vec<(String, usize)> = blocks
        .iter()
        .enumerate()
        .map(|(at, (name, _))| (code_of(&locales, name), at))
        .collect();
    // English first: it is what a language with no pages of its own reads.
    tongues.sort_by_key(|(code, _)| (code != "en", code.clone()));
    assert_eq!(
        tongues[0].0, "en",
        "docs/help/_Sidebar.md has no English block"
    );
    let mut out = String::new();
    let mut table = String::new();
    for (code, at) in &tongues {
        let name = code.to_ascii_uppercase().replace('-', "_");
        let _ = writeln!(out, "pub static {name}: &[Page] = &[");
        entry(&mut out, &help, &homes[*at], None, 0);
        for (n, one) in blocks[*at].1.iter().enumerate() {
            entry(&mut out, &help, &homes[*at], Some(one), n + 1);
        }
        let _ = writeln!(out, "];");
        let _ = write!(table, "({code:?}, {name}), ");
    }
    let _ = writeln!(out, "pub static TONGUES: &[(&str, &[Page])] = &[{table}];");
    weighed(&mut out, &help);
    let target = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default()).join("pages.rs");
    std::fs::write(&target, out).unwrap_or_else(|why| panic!("{}: {why}", target.display()));
}
