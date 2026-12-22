use super::*;
use crate::plugin_bridge::linked::tests::link;

fn made(at: PathBuf) -> PathBuf {
    std::fs::create_dir_all(&at).unwrap();
    at
}

#[test]
fn a_folder_and_all_in_it_are_tistys_whether_there_yet_or_not() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty").join("data"));
    let own = OwnFolders::of(vec![data.clone()]);

    assert!(own.hold(&data));
    assert!(own.hold(&data.join("docs").join("not-yet.md")));
    assert!(own.hold(&data.join("DOCS").join("a.md")));
}

#[test]
fn a_folder_beside_or_above_it_is_not() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty"));
    let own = OwnFolders::of(vec![data]);

    assert!(!own.hold(room.path()));
    assert!(!own.hold(&room.path().join("a.md")));
    assert!(!own.hold(&room.path().join("tisty-notes").join("a.md")));
}

#[test]
fn a_link_to_it_is_no_way_in() {
    let room = tempfile::tempdir().unwrap();
    let data = made(room.path().join("tisty"));
    let door = room.path().join("door");
    if !link(&data, &door) {
        return;
    }
    let own = OwnFolders::of(vec![data]);

    assert!(own.hold(&door));
    assert!(own.hold(&door.join("docs").join("a.md")));
}

#[test]
fn moved_elsewhere_with_a_link_in_its_place_it_is_tistys_in_both() {
    let room = tempfile::tempdir().unwrap();
    let real = made(room.path().join("disk").join("kept"));
    let named = room.path().join("tisty");
    if !link(&real, &named) {
        return;
    }
    let own = OwnFolders::of(vec![named.clone()]);

    assert!(own.hold(&named.join("a.md")));
    assert!(own.hold(&real.join("a.md")));
}
