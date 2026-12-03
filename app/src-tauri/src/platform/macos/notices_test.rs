use super::center::provisioned;
use super::task_of;
use crate::booking::Ring;

#[test]
fn only_a_bundle_carrying_its_profile_may_mark_a_reminder_urgent() {
    let room = tempfile::tempdir().unwrap();
    let bundle = room.path().join("Tisty.app");
    std::fs::create_dir_all(bundle.join("Contents")).unwrap();
    assert!(!provisioned(&bundle));

    std::fs::write(
        bundle.join("Contents/embedded.provisionprofile"),
        b"profile",
    )
    .unwrap();
    assert!(provisioned(&bundle));
}

#[test]
fn a_click_on_a_reminder_finds_its_task_in_the_key() {
    let key = Ring {
        task: "01KA7B3VJ9RZ0Q8M5N2X4Y6W1T".to_string(),
        at: jiff::Timestamp::UNIX_EPOCH,
        heading: "Recordatorio".to_string(),
        title: "comprar pan".to_string(),
        heard: true,
        urgent: false,
    }
    .key();

    assert_eq!(task_of(&key), Some("01KA7B3VJ9RZ0Q8M5N2X4Y6W1T"));
    assert_eq!(task_of("another-app-1"), None);
    assert_eq!(task_of("tisty-0a1b"), None);
}
