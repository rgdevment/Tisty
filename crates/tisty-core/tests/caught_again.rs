//! A library that says the same warning over and over never spends the room of what it has not said yet.

use tisty_core::witness;

#[test]
fn a_warning_said_again_and_again_leaves_room_for_a_new_one() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("tisty.log");
    witness::keeps(at.clone(), false);
    witness::catches(witness::channel::WINDOW);

    for _ in 0..250 {
        log::warn!(target: "tauri::manager", "the same thing again");
    }
    log::error!(target: "tauri::manager", "something else broke");

    let text = std::fs::read_to_string(&at).unwrap();
    let same = text
        .lines()
        .filter(|one| one.contains("the same thing again"))
        .count();
    assert_eq!(same, 1, "{text}");
    assert!(text.contains("something else broke"), "{text}");
    assert!(!text.contains(witness::LIBRARIES_TOO_MUCH), "{text}");
}
