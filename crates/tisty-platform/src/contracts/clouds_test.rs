use std::path::Path;

use super::cloud::{DRIVE, DROPBOX, ICLOUD};
use super::{CloudFolders, mine};
use crate::conformance;

struct Plain;

impl CloudFolders for Plain {
    fn away(&self, _at: &Path) -> bool {
        false
    }
}

#[test]
fn the_shared_root_is_what_we_take_from_a_drive() {
    let room = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(room.path().join("My Drive")).unwrap();
    std::fs::create_dir_all(room.path().join("Other computers").join("salvia 07")).unwrap();

    assert_eq!(mine(room.path()), Some(room.path().join("My Drive")));
}

#[test]
fn a_drive_holding_only_machine_backups_gives_us_nowhere_both_could_meet() {
    let room = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(room.path().join("Other computers").join("salvia 07")).unwrap();

    assert_eq!(mine(room.path()), None);
}

#[test]
fn the_drive_we_offer_is_the_one_the_other_machine_will_also_reach() {
    let room = tempfile::tempdir().unwrap();
    let drive = room
        .path()
        .join("Library/CloudStorage/GoogleDrive-mario@example.com");
    std::fs::create_dir_all(drive.join("My Drive")).unwrap();

    assert_eq!(
        Plain.found(DRIVE, room.path()),
        Some(drive.join("My Drive"))
    );
}

#[test]
fn icloud_comes_first_where_nothing_says_otherwise() {
    assert_eq!(Plain.ordered().first().map(|(key, _)| *key), Some(ICLOUD));
}

#[test]
fn dropbox_is_found_by_what_its_own_file_says() {
    let room = tempfile::tempdir().unwrap();
    let kept = room.path().join("elsewhere").join("Dropbox");
    std::fs::create_dir_all(&kept).unwrap();
    std::fs::create_dir_all(room.path().join(".dropbox")).unwrap();
    let said = serde_json::json!({ "personal": { "path": kept } });
    std::fs::write(room.path().join(".dropbox/info.json"), said.to_string()).unwrap();

    assert_eq!(Plain.found(DROPBOX, room.path()), Some(kept));
}

#[test]
fn the_default_folders_keep_the_contract() {
    let room = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(
        room.path()
            .join("Library/Mobile Documents/com~apple~CloudDocs"),
    )
    .unwrap();

    conformance::clouds(&Plain, room.path());
}
