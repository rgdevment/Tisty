use super::*;

fn opened(room: &std::path::Path) -> Session {
    let paths = tisty_core::Paths::new(room.join("data"), room.join("config"));
    let session = Session::at(paths).unwrap();
    let mut store = tisty_core::Store::open(
        session.paths.store(),
        tisty_core::DeviceId(device(&session)),
    )
    .unwrap();
    store
        .append(tisty_core::Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::TaskAdd::new("algo", "a0"),
        })
        .unwrap();
    session
}

fn mine(session: &Session) -> Option<record::Record> {
    record::own(&session.paths, &device(session), Timestamp::now())
}

fn sent_before(session: &Session) {
    let live = record::Record {
        relay: record::VERSION,
        written: Timestamp::now() - jiff::SignedDuration::from_mins(5),
        rows: Vec::new(),
        off: false,
        wiped_all: None,
    };
    let at = record::own_file(&session.paths, &device(session)).unwrap();
    std::fs::write(at, live.bytes()).unwrap();
}

#[test]
fn retire_lays_a_tombstone_over_a_record_a_relay_build_left_standing_and_says_so_once() {
    let room = tempfile::tempdir().unwrap();
    let session = opened(room.path());
    assert!(!retire(&session));
    sent_before(&session);
    assert!(!mine(&session).unwrap().is_tombstone());
    assert!(retire(&session));
    assert!(mine(&session).unwrap().is_tombstone());
    assert!(!retire(&session));
}

#[test]
fn retire_forgets_the_local_notes_a_relay_build_left_in_the_cache() {
    let room = tempfile::tempdir().unwrap();
    let session = opened(room.path());
    let notes = session.paths.cache().join("relay");
    std::fs::create_dir_all(&notes).unwrap();
    std::fs::write(notes.join("s1-0000000000000000.json"), "{}").unwrap();
    assert!(!retire(&session));
    assert!(!notes.exists());
}
