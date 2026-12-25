use std::path::{Path, PathBuf};

const LETS_ONE_IN: &[&str] = &[
    "tisty_plugin::install",
    "tisty_plugin::update",
    "tisty_plugin::admit",
    "tisty_plugin::archive",
];

fn sources(at: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(at)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .flat_map(|path| match path.is_dir() {
            true => sources(&path),
            false => vec![path],
        })
        .collect()
}

#[test]
fn nothing_an_agent_reaches_installs_updates_or_allows_a_plugin() {
    let all = sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"));
    assert!(all.iter().any(|one| one.ends_with("plugin_guides.rs")));

    for file in all {
        let text = std::fs::read_to_string(&file).unwrap();
        for word in LETS_ONE_IN {
            assert!(!text.contains(word), "{} names {word}", file.display());
        }
    }
}
