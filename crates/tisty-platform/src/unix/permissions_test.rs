use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use crate::{Current, Permissions, conformance};

fn mode_of(at: &Path) -> u32 {
    std::fs::metadata(at).unwrap().permissions().mode() & 0o777
}

#[test]
fn permissions_keep_the_contract() {
    let room = tempfile::tempdir().unwrap();
    conformance::permissions(&Current, room.path());
}

#[test]
fn the_key_folder_answers_to_this_user_alone() {
    let room = tempfile::tempdir().unwrap();
    let private = room.path().join("private");
    std::fs::create_dir_all(&private).unwrap();

    Current.key_alone(&private).unwrap();

    assert_eq!(mode_of(&private), 0o700);
}

#[test]
fn a_file_kept_alone_is_read_and_written_by_this_user_only() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("held");
    std::fs::write(&at, b"x").unwrap();

    Current.ours_alone(&at).unwrap();

    assert_eq!(mode_of(&at), 0o600);
}

#[test]
fn a_private_file_is_born_narrowed() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("secret");

    Current.made_private(&at).unwrap();

    assert_eq!(mode_of(&at), 0o600);
}

#[test]
fn only_windows_has_a_home_to_hide() {
    let room = tempfile::tempdir().unwrap();

    assert!(Current.tucked(room.path()).is_ok());
    assert!(!room.path().join(".kept").exists());
}
