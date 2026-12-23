// One binary for the crate: each file here on its own would be linked again on every change.
mod contract;
mod drawing;
mod drawn_as_read;
mod edges;
mod emoji_escaped;
mod front;
mod idea;
mod page;
mod plugins;
mod printing;
mod reference;
mod short;
mod snapshots;
mod speed;
mod standard;
mod transform;
mod typed;

#[test]
fn every_file_here_runs() {
    let listed = include_str!("main.rs");
    let missed: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/tests"))
        .unwrap()
        .filter_map(|one| {
            Some(
                one.unwrap()
                    .file_name()
                    .to_str()?
                    .strip_suffix(".rs")?
                    .to_owned(),
            )
        })
        .filter(|name| name != "main" && !listed.lines().any(|line| line == format!("mod {name};")))
        .collect();
    assert!(missed.is_empty(), "tests/main.rs does not list {missed:?}");
}
