use std::os::windows::fs::OpenOptionsExt;

use super::{OFFLINE, RECALL_ON_DATA_ACCESS, RECALL_ON_OPEN, REPARSE_POINT, System, marked};
use crate::{Placeholders, conformance};

const EXTENDED_ATTRIBUTES: u32 = 0x0004_0000;
const ARCHIVE: u32 = 0x0000_0020;

#[test]
fn each_bit_a_keeper_sets_reads_as_a_hole() {
    assert!(marked(OFFLINE));
    assert!(marked(RECALL_ON_DATA_ACCESS));
    assert!(marked(REPARSE_POINT | RECALL_ON_OPEN));
    assert!(marked(ARCHIVE | RECALL_ON_DATA_ACCESS));
}

#[test]
fn a_file_carrying_extended_attributes_is_not_accused_of_being_a_hole() {
    assert!(!marked(ARCHIVE | EXTENDED_ATTRIBUTES));
    assert!(!marked(ARCHIVE));
    assert!(!marked(REPARSE_POINT));
}

#[test]
fn a_file_windows_marks_offline_is_held_away_and_a_plain_one_is_not() {
    let room = tempfile::tempdir().unwrap();
    let away = room.path().join("away");
    std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .attributes(OFFLINE)
        .open(&away)
        .unwrap();
    let plain = room.path().join("plain");
    std::fs::write(&plain, b"here").unwrap();

    assert!(System.held_away(&away));
    conformance::placeholders(&System, &plain);
}
