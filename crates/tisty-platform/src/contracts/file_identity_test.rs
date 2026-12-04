use crate::{Current, FileIdentity, conformance};

#[test]
fn file_identity_keeps_the_contract() {
    let room = tempfile::tempdir().unwrap();
    let one = room.path().join("one");
    let link = room.path().join("link");
    let other = room.path().join("other");
    std::fs::write(&one, "one").unwrap();
    std::fs::hard_link(&one, &link).unwrap();
    std::fs::write(&other, "other").unwrap();

    conformance::file_identity(&Current, &one, &link, &other);
    assert_eq!(Current.told_apart(&one), Current.told_apart(&link));
    assert_ne!(Current.told_apart(&one), Current.told_apart(&other));
}

#[test]
fn a_path_that_is_not_there_is_told_apart_by_nothing() {
    let room = tempfile::tempdir().unwrap();

    assert_eq!(Current.told_apart(&room.path().join("gone")), None);
}

#[test]
fn a_mark_is_volume_and_index_in_hexadecimal_and_none_without_an_index() {
    assert_eq!(super::mark(0x1f, 0xa).as_deref(), Some("1f:a"));
    assert_eq!(super::mark(0x1f, 0), None);
}
