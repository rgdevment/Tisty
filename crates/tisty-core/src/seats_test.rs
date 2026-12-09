use super::*;

#[test]
fn a_taken_seat_is_open_until_it_is_dropped() {
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    let id = seat.id().to_string();
    assert!(open(cache.path(), &id));

    drop(seat);
    assert!(!open(cache.path(), &id));
}

#[test]
fn a_lead_is_read_back_with_its_seat_and_time() {
    let cache = tempfile::tempdir().unwrap();
    let at = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let lead = Lead {
        seat: "00ff00ff00ff00ff".to_string(),
        parent: None,
        at,
    };
    led(cache.path(), "01M9E33JCZJ8Q17AGN9TAFX19F", &lead);

    assert_eq!(
        lead_of(cache.path(), "01M9E33JCZJ8Q17AGN9TAFX19F"),
        Some(lead)
    );
}

#[test]
fn two_seats_get_different_ids() {
    let cache = tempfile::tempdir().unwrap();
    let one = Seat::take(cache.path()).unwrap();
    let other = Seat::take(cache.path()).unwrap();
    assert_ne!(one.id(), other.id());
    assert_eq!(one.id().len(), 16);
    assert!(open(cache.path(), one.id()));
    assert!(open(cache.path(), other.id()));
}

#[test]
fn an_unknown_or_malformed_seat_is_not_open() {
    let cache = tempfile::tempdir().unwrap();
    assert!(!open(cache.path(), "00ff00ff00ff00ff"));
    assert!(!open(cache.path(), "short"));
    assert!(!open(cache.path(), "../../etc/passwd0"));
    assert!(!open(cache.path(), "zzzzzzzzzzzzzzzz"));
    assert!(!open(cache.path(), ""));
}

#[test]
fn a_lead_with_a_malformed_task_or_seat_is_neither_written_nor_read() {
    let cache = tempfile::tempdir().unwrap();
    let at = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    led(
        cache.path(),
        "../escape",
        &Lead {
            seat: "00ff00ff00ff00ff".to_string(),
            parent: None,
            at,
        },
    );
    led(
        cache.path(),
        "",
        &Lead {
            seat: "00ff00ff00ff00ff".to_string(),
            parent: None,
            at,
        },
    );
    led(
        cache.path(),
        &"A".repeat(33),
        &Lead {
            seat: "00ff00ff00ff00ff".to_string(),
            parent: None,
            at,
        },
    );
    led(
        cache.path(),
        "TASK",
        &Lead {
            seat: "not-a-seat".to_string(),
            parent: None,
            at,
        },
    );
    assert!(!cache.path().join(LEADS).exists());
    assert_eq!(lead_of(cache.path(), "../escape"), None);
    assert_eq!(lead_of(cache.path(), ""), None);
    assert_eq!(lead_of(cache.path(), "TASK"), None);

    std::fs::create_dir_all(cache.path().join(LEADS)).unwrap();
    std::fs::write(cache.path().join(LEADS).join("TASK"), "not-a-seat 123").unwrap();
    assert_eq!(lead_of(cache.path(), "TASK"), None);
}

#[test]
fn sweep_removes_a_seat_whose_lock_is_free_and_keeps_a_held_one() {
    let cache = tempfile::tempdir().unwrap();
    let held = Seat::take(cache.path()).unwrap();
    let ended = cache.path().join(SEATS).join("00ff00ff00ff00ff");
    std::fs::write(&ended, "").unwrap();

    sweep(cache.path(), std::time::SystemTime::now());

    assert!(!ended.exists());
    assert!(open(cache.path(), held.id()));
    assert!(cache.path().join(SEATS).join(held.id()).exists());
}

#[test]
fn sweep_removes_a_lead_older_than_a_week_and_keeps_a_fresh_one() {
    let cache = tempfile::tempdir().unwrap();
    let at = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    led(
        cache.path(),
        "OLD",
        &Lead {
            seat: "00ff00ff00ff00ff".to_string(),
            parent: None,
            at,
        },
    );
    led(
        cache.path(),
        "NEW",
        &Lead {
            seat: "00ff00ff00ff00ff".to_string(),
            parent: None,
            at,
        },
    );
    let now = std::time::SystemTime::now();

    sweep(
        cache.path(),
        now + std::time::Duration::from_secs(6 * 86_400),
    );
    assert!(cache.path().join(LEADS).join("OLD").exists());

    let later = now + std::time::Duration::from_secs(8 * 86_400);
    let fresh = cache.path().join(LEADS).join("NEW");
    std::fs::File::options()
        .write(true)
        .open(&fresh)
        .unwrap()
        .set_modified(later)
        .unwrap();
    sweep(cache.path(), later);

    assert!(!cache.path().join(LEADS).join("OLD").exists());
    assert!(fresh.exists());
}

#[test]
fn a_lead_keeps_the_process_that_started_its_connection() {
    let cache = tempfile::tempdir().unwrap();
    let at = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let lead = Lead {
        seat: "00ff00ff00ff00ff".to_string(),
        parent: Some(49_820),
        at,
    };
    led(cache.path(), "TASK", &lead);

    assert_eq!(lead_of(cache.path(), "TASK"), Some(lead));
}

#[test]
fn sweep_removes_a_seat_left_half_made_and_ignores_other_files() {
    let cache = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(cache.path().join(SEATS)).unwrap();
    let half = cache.path().join(SEATS).join("00ff00ff00ff00ff.new");
    let other = cache.path().join(SEATS).join("notes.txt");
    std::fs::write(&half, "").unwrap();
    std::fs::write(&other, "").unwrap();

    sweep(cache.path(), std::time::SystemTime::now());

    assert!(!half.exists());
    assert!(other.exists());
}
