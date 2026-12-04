use std::os::windows::fs::OpenOptionsExt;

use super::System;
use crate::plain::attributes::OFFLINE;
use crate::{Placeholders, conformance};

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
