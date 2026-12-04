use super::{OFFLINE, RECALL_ON_DATA_ACCESS, RECALL_ON_OPEN, REPARSE_POINT, marked};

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
