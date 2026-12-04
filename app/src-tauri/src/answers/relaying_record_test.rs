use super::*;
use tisty_core::relay::record::{Git, Local, Upstream};

const REPO: &str = "github.com/example/relay-test";

fn carry(paths: &tisty_core::Paths, device: &str) {
    let mut store =
        tisty_core::Store::open(paths.store(), tisty_core::DeviceId(device.into())).unwrap();
    store
        .append(tisty_core::Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: tisty_core::event::TaskAdd::new("algo", "a0"),
        })
        .unwrap();
}

fn opened(room: &std::path::Path) -> Session {
    let paths = tisty_core::Paths::new(room.join("data"), room.join("config"));
    let session = Session::at(paths).unwrap();
    carry(&session.paths, &device(&session));
    session
}

fn local(last: Timestamp) -> Local {
    let mut one = Local::fresh("/work", last);
    one.origin = Some(REPO.into());
    one.client = Some("claude-code".into());
    one.git = Some(Git {
        branch: Some("main".into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 1,
        ahead: 0,
        behind: 0,
        upstream: Upstream::Set,
    });
    one.checked = Some(last);
    one
}

fn on(session: &mut Session, since: Timestamp, sends: &[&str]) {
    session
        .keep(|config| {
            let mut consent = Consent::new(since);
            consent.sends = sends.iter().map(|one| one.to_string()).collect();
            config.relay = Some(consent);
        })
        .unwrap();
}

fn minutes_ago(minutes: i64) -> Timestamp {
    Timestamp::now() - jiff::SignedDuration::from_mins(minutes)
}

fn mine(session: &Session) -> Option<tisty_core::relay::record::Record> {
    record::own(&session.paths, &device(session), Timestamp::now())
}

#[cfg(feature = "relay")]
#[test]
fn tending_with_the_switch_off_leaves_no_file_and_forgets_the_locals() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    tend(&mut session, Pace::Person);
    assert!(mine(&session).is_none());
    assert!(record::locals(session.paths.cache(), Timestamp::now()).is_empty());
}

#[cfg(not(feature = "relay"))]
#[test]
fn tending_does_nothing_while_the_relay_is_compiled_out() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    tend(&mut session, Pace::Person);
    assert!(mine(&session).is_none());
    assert_eq!(
        record::locals(session.paths.cache(), Timestamp::now()).len(),
        1
    );
}

#[cfg(feature = "relay")]
#[test]
fn tending_with_a_repo_sent_writes_its_row() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    tend(&mut session, Pace::Hooks);
    assert_eq!(mine(&session).unwrap().rows.len(), 1);
}

#[cfg(feature = "relay")]
#[test]
fn the_person_pace_rewrites_for_a_new_last_word_and_the_hooks_pace_does_not() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(5)));
    tend(&mut session, Pace::Hooks);
    let first = mine(&session).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(20));
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(3)));
    tend(&mut session, Pace::Hooks);
    assert_eq!(mine(&session).unwrap().written, first.written);
    tend(&mut session, Pace::Person);
    let after = mine(&session).unwrap();
    assert!(after.written > first.written);
    assert!(after.rows[0].last > first.rows[0].last);
}

#[cfg(feature = "relay")]
#[test]
fn a_wipe_from_another_computer_turns_this_one_off_and_keeps_its_name() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    let now = Timestamp::now();
    carry(&session.paths, "dev_other");
    assert!(record::lay_down(
        &session.paths,
        "dev_other",
        Some(now - jiff::SignedDuration::from_mins(5)),
        now - jiff::SignedDuration::from_mins(4)
    ));

    tend(&mut session, Pace::Hooks);

    assert!(session.config.relay.is_none());
    assert_eq!(session.config.relay_wiped_by.as_deref(), Some(""));
    assert!(record::locals(session.paths.cache(), Timestamp::now()).is_empty());
    assert!(mine(&session).is_none_or(|one| one.is_tombstone()));
    let said = serde_json::to_value(as_relaying(&session)).unwrap();
    assert_eq!(said["wipedBy"], "");
    assert_eq!(said["kept"]["on"], false);
}

#[cfg(feature = "relay")]
#[test]
fn retire_says_yes_only_when_a_live_file_was_standing_and_lays_a_tombstone() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    assert!(!retire(&session));
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    tend(&mut session, Pace::Hooks);
    assert!(retire(&session));
    assert!(mine(&session).unwrap().is_tombstone());
    assert!(!retire(&session));
}

#[test]
fn the_answer_carries_what_is_kept_in_the_shape_the_window_reads() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    let said = serde_json::to_value(as_relaying(&session)).unwrap();
    assert_eq!(said["kept"]["on"], true);
    assert_eq!(said["kept"]["sends"][0], REPO);
    assert_eq!(said["kept"]["here"][0]["computer"]["kind"], "here");
    assert_eq!(said["kept"]["here"][0]["openTurn"], true);
    assert!(said["wipedBy"].is_null());
}

#[cfg(feature = "relay")]
#[test]
fn retire_forgets_the_locals_so_the_next_tend_does_not_trample_the_tombstone() {
    let room = tempfile::tempdir().unwrap();
    let mut session = opened(room.path());
    on(&mut session, minutes_ago(60), &[REPO]);
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    tend(&mut session, Pace::Hooks);
    assert!(retire(&session));
    assert!(record::locals(session.paths.cache(), Timestamp::now()).is_empty());
    tend(&mut session, Pace::Hooks);
    assert!(mine(&session).unwrap().is_tombstone());
}

#[test]
fn retire_forgets_the_locals_even_when_no_file_was_standing() {
    let room = tempfile::tempdir().unwrap();
    let session = opened(room.path());
    record::keep(session.paths.cache(), "s1", &local(minutes_ago(1)));
    assert!(!retire(&session));
    assert!(record::locals(session.paths.cache(), Timestamp::now()).is_empty());
}

#[test]
fn the_wipe_is_laid_down_when_the_computer_has_a_segment_and_not_when_it_has_none() {
    let room = tempfile::tempdir().unwrap();
    let session = opened(room.path());
    let now = Timestamp::now();
    assert!(record::lay_down(
        &session.paths,
        &device(&session),
        Some(now),
        now
    ));
    assert!(mine(&session).unwrap().wiped_all.is_some());

    let bare = tempfile::tempdir().unwrap();
    let paths = tisty_core::Paths::new(bare.path().join("data"), bare.path().join("config"));
    assert!(!record::lay_down(&paths, "dev_nobody", Some(now), now));
    assert!(record::own(&paths, "dev_nobody", now).is_none());
}

#[test]
fn the_ordinary_answer_does_not_carry_the_wipe_result() {
    let room = tempfile::tempdir().unwrap();
    let session = opened(room.path());
    let said = serde_json::to_value(as_relaying(&session)).unwrap();
    assert!(said.get("wipeSent").is_none());
}
