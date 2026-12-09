use std::os::unix::fs::PermissionsExt;
use std::process::Command;

use crate::{Current, Processes, conformance};

#[test]
fn processes_keep_the_contract() {
    let mut long = Command::new("/bin/sh");
    long.args(["-c", "sleep 30 & sleep 30"]);

    conformance::processes(&Current, long);
}

#[test]
fn only_a_file_with_an_execute_bit_is_runnable() {
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().join("tool");
    std::fs::write(&at, "x").unwrap();
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert!(!Current.runnable(&at));
    std::fs::set_permissions(&at, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert!(Current.runnable(&at));
    assert!(!Current.runnable(dir.path()));
}

#[test]
fn the_parent_of_a_test_run_has_a_name() {
    let name = Current.parent_name();

    assert!(name.is_some_and(|name| !name.is_empty() && !name.contains('/')));
}

#[test]
fn the_parent_of_a_test_run_has_an_id_other_than_its_own() {
    let parent = Current.parent_id();

    assert!(parent.is_some_and(|parent| parent != std::process::id()));
}
