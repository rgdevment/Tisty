use super::{SF_DATALESS, System, dataless};
use crate::conformance;

const ARCHIVE: u32 = 0x0000_0020;

#[test]
fn a_file_whose_bytes_live_only_in_the_cloud_is_told_by_its_flag_alone() {
    assert!(dataless(SF_DATALESS));
    assert!(dataless(SF_DATALESS | ARCHIVE));
    assert!(!dataless(ARCHIVE));
}

#[test]
fn a_file_written_here_is_not_held_away() {
    let room = tempfile::tempdir().unwrap();
    let plain = room.path().join("plain");
    std::fs::write(&plain, b"here").unwrap();

    conformance::placeholders(&System, &plain);
}
