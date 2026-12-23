// One binary for the crate: each file here on its own would be linked again on every change.
mod arriving;
mod arriving_audit;
mod arriving_breaks;
mod arriving_bugs;
mod arriving_copied_html;
mod arriving_indent;
mod arriving_invariant;
mod arriving_marks;
mod arriving_noise;
mod arriving_real_clipboard;
mod arriving_sources;
mod arriving_spaces;
mod arriving_tables;
mod arriving_written;
mod beside;
mod catchingup;
mod caught;
mod caught_again;
mod caught_cap;
mod common;
mod earlier_stores;
mod for_person;
mod guarding;
mod leaving_word;
mod markdown_contract;
mod mending;
mod model_docs;
mod model_tasks;
mod ordering;
mod pages;
mod pages_files;
mod parcelled;
mod rig;
mod roundtrip;
mod sharing_kept;
mod signed_parcels;
mod tagged;
mod task_contract;
mod telling;
mod torn;
mod unshared;
mod untouched;
mod word;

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
