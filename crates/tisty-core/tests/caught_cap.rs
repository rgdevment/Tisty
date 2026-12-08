//! The libraries may say a great deal; only so much of it is written down.

use tisty_core::witness;

#[test]
fn the_libraries_are_written_down_up_to_a_limit_and_then_only_said_so() {
    let room = tempfile::tempdir().unwrap();
    let at = room.path().join("tisty.log");
    witness::keeps(at.clone(), false);
    witness::catches(witness::channel::WINDOW);

    for each in 0..250 {
        log::warn!(target: "tauri::manager", "something odd number {each}");
    }
    let text = std::fs::read_to_string(&at).unwrap();
    let said = text
        .lines()
        .filter(|one| one.contains(witness::LIBRARY_WARNED))
        .count();
    let over = text
        .lines()
        .filter(|one| one.contains(witness::LIBRARIES_TOO_MUCH))
        .count();
    assert_eq!(said, 200, "{text}");
    assert_eq!(over, 1, "{text}");
}
