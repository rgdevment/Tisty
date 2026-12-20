use std::path::{Path, PathBuf};

use super::*;

#[test]
fn a_flush_is_counted_once_and_the_count_starts_over() {
    let file = tempfile::tempfile().unwrap();
    flushes_from_now();

    flushed(&file).unwrap();
    flushed(&file).unwrap();

    assert_eq!(flushes_from_now(), 2);
    assert_eq!(flushes_from_now(), 0);
}

fn sources(under: &Path, found: &mut Vec<PathBuf>) {
    for leaf in std::fs::read_dir(under).unwrap() {
        let at = leaf.unwrap().path();
        if at.is_dir() {
            sources(&at, found);
        } else if at.extension().is_some_and(|one| one == "rs") {
            found.push(at);
        }
    }
}

/// The gauge holds what a tick and a round flush by this count alone, so a flush made around it is
/// a cost nobody sees.
#[test]
fn nothing_a_tick_or_a_round_runs_flushes_without_being_counted() {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    for one in ["tisty-core", "tisty-session", "tisty-sync", "tisty-carrier"] {
        sources(&crates.join(one).join("src"), &mut found);
    }
    let around: Vec<_> = found
        .iter()
        .filter(|at| {
            let name = at.file_name().unwrap().to_string_lossy();
            name != "counting.rs" && !name.ends_with("_test.rs") && !name.ends_with("_tests.rs")
        })
        .filter(|at| {
            let said = std::fs::read_to_string(at).unwrap();
            [".sync_all()", ".sync_data()"]
                .iter()
                .any(|one| said.contains(one))
        })
        .collect();
    assert!(found.len() > 100, "only {} sources were read", found.len());
    assert!(around.is_empty(), "flushed around the count: {around:?}");
}
