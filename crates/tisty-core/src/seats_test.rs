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

#[test]
fn a_lead_idles_at_sixty_minutes_and_never_when_written_ahead_of_now() {
    let now = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let lead = |ago: i64| Lead {
        seat: "00ff00ff00ff00ff".to_string(),
        parent: None,
        at: jiff::Timestamp::from_second(1_700_000_000 - ago).unwrap(),
    };

    assert!(!lead(59 * 60 + 59).idle(now));
    assert!(lead(60 * 60).idle(now));
    assert!(lead(61 * 60).idle(now));
    assert!(!lead(0).idle(now));
    assert!(!lead(-3600).idle(now));
}

fn left_over(cache: &Path) -> (String, PathBuf) {
    let folder = cache.join("seats");
    std::fs::create_dir_all(&folder).unwrap();
    let id = "00ff00ff00ff00ff".to_string();
    let at = folder.join(&id);
    std::fs::write(&at, b"").unwrap();
    (id, at)
}

#[test]
fn a_seat_left_with_no_session_is_not_open_even_while_another_reader_holds_it_shared() {
    let cache = tempfile::tempdir().unwrap();
    let (id, at) = left_over(cache.path());
    let reader = File::options().read(true).write(true).open(&at).unwrap();
    reader.try_lock_shared().unwrap();

    assert!(!open(cache.path(), &id));

    reader.unlock().unwrap();
}

#[test]
fn a_held_seat_is_open_for_every_reader_that_looks_at_once() {
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    let id = seat.id().to_string();
    let path = cache.path().to_path_buf();

    let readers: Vec<_> = (0..4)
        .map(|_| {
            let (path, id) = (path.clone(), id.clone());
            std::thread::spawn(move || (0..50).all(|_| open(&path, &id)))
        })
        .collect();

    assert!(open(cache.path(), &id));
    for one in readers {
        assert!(one.join().unwrap());
    }
}

#[test]
fn after_a_look_the_sweep_still_removes_the_leftover_and_a_new_seat_is_taken() {
    let cache = tempfile::tempdir().unwrap();
    let (id, at) = left_over(cache.path());
    assert!(!open(cache.path(), &id));

    sweep(cache.path(), std::time::SystemTime::now());

    assert!(!at.exists());
    let seat = Seat::take(cache.path()).unwrap();
    assert!(open(cache.path(), seat.id()));
}
