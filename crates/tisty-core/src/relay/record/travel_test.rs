use super::*;
use crate::relay::record::local::{Git, Local};
use crate::relay::record::{format::Upstream, keep};

const REPO_A: &str = "github.com/a/b";
const REPO_B: &str = "github.com/a/c";

struct Seat {
    _dir: tempfile::TempDir,
    paths: Paths,
    store: String,
}

fn bare_seat() -> Seat {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
    let store = crate::store::identity(paths.store()).unwrap();
    Seat {
        _dir: dir,
        paths,
        store,
    }
}

fn carry(paths: &Paths, device: &str) {
    let mut store = crate::Store::open(paths.store(), crate::DeviceId(device.into())).unwrap();
    store
        .append(crate::Op::TaskAdd {
            id: ulid::Ulid::generate(),
            d: crate::event::TaskAdd::new("algo", "a0"),
        })
        .unwrap();
}

fn seat() -> Seat {
    let seat = bare_seat();
    carry(&seat.paths, "dev-a");
    seat
}

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn base() -> Timestamp {
    at("2026-12-01T12:00:00Z")
}

fn plus(minutes: i64) -> Timestamp {
    base() + SignedDuration::from_mins(minutes)
}

fn local(origin: &str, branch: &str, last: Timestamp) -> Local {
    let mut one = Local::fresh("/work", last);
    one.origin = Some(origin.into());
    one.client = Some("claude-code".into());
    one.git = Some(Git {
        branch: Some(branch.into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 1,
        ahead: 0,
        behind: 0,
        upstream: Upstream::Set,
    });
    one.checked = Some(last);
    one
}

fn consent(sends: &[&str]) -> Consent {
    let mut one = Consent::new(at("2026-12-01T00:00:00Z"));
    one.sends = sends.iter().map(|one| one.to_string()).collect();
    one
}

fn rebuild(paths: &Paths, device: &str, consent: &Consent, now: Timestamp) -> bool {
    super::rebuild(paths, device, consent, now, Pace::Hooks)
}

fn upkeep(paths: &Paths, consent: Option<&Consent>, device: &str, now: Timestamp) -> Upkept {
    super::upkeep(paths, consent, device, now, Pace::Hooks)
}

fn mine(seat: &Seat) -> Record {
    own(&seat.paths, "dev-a", plus(60)).unwrap()
}

fn others_file(seat: &Seat, device: &str, record: &Record) {
    assert!(written(
        &own_file(&seat.paths, device).unwrap(),
        &record.bytes()
    ));
}

#[test]
fn only_the_origins_the_person_sends_travel() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    keep(seat.paths.cache(), "s2", &local(REPO_B, "main", plus(0)));
    assert!(rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(1)));
    let record = mine(&seat);
    assert_eq!(record.rows.len(), 1);
    assert_eq!(
        Some(record.rows[0].repo.clone()),
        crate::relay::record::key(&seat.store, REPO_A)
    );
}

#[test]
fn an_origin_left_out_does_not_travel_even_if_it_is_sent() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    let mut said = consent(&[REPO_A]);
    said.left_out.insert("github.com/a".into());
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    assert!(own(&seat.paths, "dev-a", plus(2)).is_none());
}

#[test]
fn without_any_origin_sent_no_file_is_written() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    assert!(rebuild(&seat.paths, "dev-a", &consent(&[]), plus(1)));
    assert!(!own_file(&seat.paths, "dev-a").unwrap().exists());
}

#[test]
fn two_sessions_on_the_same_repo_and_branch_make_one_row_and_other_branches_more() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    keep(seat.paths.cache(), "s2", &local(REPO_A, "main", plus(1)));
    keep(seat.paths.cache(), "s3", &local(REPO_A, "feat/y", plus(2)));
    rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(3));
    let record = mine(&seat);
    assert_eq!(record.rows.len(), 2);
    assert_eq!(record.rows[0].branch.as_deref(), Some("feat/y"));
    assert_eq!(record.rows[1].branch.as_deref(), Some("main"));
    assert_eq!(record.rows[1].last, plus(1));
}

#[test]
fn no_more_than_twelve_rows_travel_and_the_newest_stay() {
    let seat = seat();
    for n in 0..15 {
        keep(
            seat.paths.cache(),
            &format!("s{n}"),
            &local(REPO_A, &format!("b{n}"), plus(n)),
        );
    }
    rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(20));
    let record = mine(&seat);
    assert_eq!(record.rows.len(), ROWS_AT_MOST);
    assert_eq!(record.rows[0].branch.as_deref(), Some("b14"));
    assert!(
        record
            .rows
            .iter()
            .all(|row| row.branch.as_deref() != Some("b0"))
    );
}

#[test]
fn a_session_without_git_facts_or_origin_adds_nothing() {
    let seat = seat();
    let mut bare = local(REPO_A, "main", plus(0));
    bare.git = None;
    keep(seat.paths.cache(), "s1", &bare);
    let mut lost = local(REPO_A, "main", plus(0));
    lost.origin = None;
    keep(seat.paths.cache(), "s2", &lost);
    rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(1));
    assert!(own(&seat.paths, "dev-a", plus(2)).is_none());
}

#[test]
fn a_new_last_word_alone_does_not_rewrite_before_fifteen_minutes_but_does_after() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    assert_eq!(mine(&seat).written, plus(1));

    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(5)));
    rebuild(&seat.paths, "dev-a", &said, plus(6));
    assert_eq!(mine(&seat).written, plus(1));

    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(16)));
    rebuild(&seat.paths, "dev-a", &said, plus(17));
    let record = mine(&seat);
    assert_eq!(record.written, plus(17));
    assert_eq!(record.rows[0].last, plus(16));
}

#[test]
fn a_changed_figure_rewrites_right_away() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    let mut more = local(REPO_A, "main", plus(2));
    more.git.as_mut().unwrap().uncommitted = 7;
    keep(seat.paths.cache(), "s1", &more);
    rebuild(&seat.paths, "dev-a", &said, plus(3));
    let record = mine(&seat);
    assert_eq!(record.written, plus(3));
    assert_eq!(record.rows[0].uncommitted, 7);
}

#[test]
fn a_turn_that_ends_rewrites_right_away() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    assert!(mine(&seat).rows[0].open_turn());
    let mut ended = local(REPO_A, "main", plus(0));
    ended.ended = Some(plus(2));
    keep(seat.paths.cache(), "s1", &ended);
    rebuild(&seat.paths, "dev-a", &said, plus(3));
    assert!(!mine(&seat).rows[0].open_turn());
}

#[test]
fn a_changed_branch_task_or_commit_rewrites_right_away() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    let mut moved = local(REPO_A, "main", plus(2));
    moved.git.as_mut().unwrap().commit = Some("bbbbbbb".into());
    keep(seat.paths.cache(), "s1", &moved);
    rebuild(&seat.paths, "dev-a", &said, plus(3));
    assert_eq!(mine(&seat).rows[0].commit.as_deref(), Some("bbbbbbb"));
    moved.task = Some(ulid::Ulid::generate().to_string());
    moved.last = plus(4);
    keep(seat.paths.cache(), "s1", &moved);
    rebuild(&seat.paths, "dev-a", &said, plus(5));
    assert_eq!(mine(&seat).written, plus(5));
}

#[test]
fn rebuilding_with_nothing_left_after_a_live_file_keeps_it_and_after_a_tombstone_writes_nothing() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    assert!(lay_down(&seat.paths, "dev-a", None, plus(2)));
    assert!(mine(&seat).is_tombstone());
    rebuild(&seat.paths, "dev-a", &consent(&[]), plus(3));
    assert!(mine(&seat).is_tombstone());
    assert_eq!(mine(&seat).written, plus(2));
    rebuild(&seat.paths, "dev-a", &said, plus(4));
    let back = mine(&seat);
    assert!(!back.is_tombstone());
    assert_eq!(back.rows.len(), 1);
}

#[test]
fn rebuild_needs_a_sound_device_and_a_store_identity() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    assert!(!rebuild(
        &seat.paths,
        "../evil",
        &consent(&[REPO_A]),
        plus(1)
    ));
    assert!(!rebuild(&seat.paths, "", &consent(&[REPO_A]), plus(1)));
    let empty = tempfile::tempdir().unwrap();
    let lost = Paths::new(empty.path().join("data"), empty.path().join("config"));
    assert!(!rebuild(&lost, "dev-a", &consent(&[REPO_A]), plus(1)));
}

#[test]
fn laying_down_none_where_there_is_no_file_creates_nothing() {
    let seat = seat();
    assert!(lay_down(&seat.paths, "dev-a", None, plus(1)));
    assert!(!own_file(&seat.paths, "dev-a").unwrap().exists());
}

#[test]
fn laying_down_none_writes_a_tombstone_over_live_rows_with_no_rows_left() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(1));
    assert!(lay_down(&seat.paths, "dev-a", None, plus(2)));
    let record = mine(&seat);
    assert!(record.is_tombstone() && record.rows.is_empty());
    assert_eq!(record.wiped_all, None);
}

#[test]
fn a_wipe_tombstone_is_not_trodden_by_laying_down_none() {
    let seat = seat();
    assert!(lay_down(&seat.paths, "dev-a", Some(plus(1)), plus(2)));
    assert_eq!(mine(&seat).wiped_all, Some(plus(1)));
    assert!(lay_down(&seat.paths, "dev-a", None, plus(3)));
    let record = mine(&seat);
    assert_eq!(record.wiped_all, Some(plus(1)));
    assert_eq!(record.written, plus(2));
}

#[test]
fn an_invalid_device_name_lays_nothing_down() {
    let seat = seat();
    assert!(!lay_down(&seat.paths, "../x", Some(plus(1)), plus(2)));
    assert!(own_file(&seat.paths, "a/b").is_none());
    assert!(own_file(&seat.paths, &"x".repeat(129)).is_none());
}

#[test]
fn others_skips_this_computer_in_any_case_and_folders_that_are_not_devices() {
    let seat = seat();
    let live = Record::tombstone(plus(0), None);
    others_file(&seat, "dev-a", &live);
    others_file(&seat, "dev-b", &live);
    std::fs::create_dir_all(seat.paths.store().join("not a device")).unwrap();
    std::fs::write(
        seat.paths.store().join("not a device").join(FILE),
        live.bytes(),
    )
    .unwrap();
    std::fs::write(seat.paths.store().join("dev-c"), b"a file").unwrap();
    let found = others(&seat.paths, "DEV-A", plus(5));
    let names: Vec<&str> = found.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["dev-b"]);
}

#[test]
fn a_wipe_from_another_computer_counts_only_after_since() {
    let seat = seat();
    others_file(&seat, "dev-b", &Record::tombstone(plus(10), Some(plus(9))));
    let since_before = plus(5);
    let since_after = plus(20);
    assert_eq!(
        wiped_elsewhere(&seat.paths, "dev-a", since_before, plus(20)),
        Some(("dev-b".into(), plus(9)))
    );
    assert_eq!(
        wiped_elsewhere(&seat.paths, "dev-a", since_after, plus(20)),
        None
    );
}

#[test]
fn the_newest_wipe_wins() {
    let seat = seat();
    others_file(&seat, "dev-b", &Record::tombstone(plus(10), Some(plus(9))));
    others_file(&seat, "dev-c", &Record::tombstone(plus(12), Some(plus(11))));
    assert_eq!(
        wiped_elsewhere(&seat.paths, "dev-a", plus(0), plus(20))
            .unwrap()
            .0,
        "dev-c"
    );
}

#[test]
fn upkeep_without_consent_leaves_a_tombstone_and_forgets_the_locals() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    rebuild(&seat.paths, "dev-a", &consent(&[REPO_A]), plus(1));
    assert_eq!(upkeep(&seat.paths, None, "dev-a", plus(2)), Upkept::Off);
    assert!(mine(&seat).is_tombstone());
    assert!(crate::relay::record::locals(seat.paths.cache(), plus(2)).is_empty());
}

#[test]
fn upkeep_with_consent_rebuilds_and_says_on() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    let said = consent(&[REPO_A]);
    assert_eq!(
        upkeep(&seat.paths, Some(&said), "dev-a", plus(1)),
        Upkept::On
    );
    assert_eq!(mine(&seat).rows.len(), 1);
}

#[test]
fn upkeep_with_a_newer_wipe_from_another_computer_says_who_and_clears_everything() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    let said = consent(&[REPO_A]);
    rebuild(&seat.paths, "dev-a", &said, plus(1));
    let later = Consent {
        since: plus(2),
        ..said.clone()
    };
    others_file(&seat, "dev-b", &Record::tombstone(plus(5), Some(plus(4))));
    assert_eq!(
        upkeep(&seat.paths, Some(&later), "dev-a", plus(6)),
        Upkept::WipedBy("dev-b".into())
    );
    assert!(mine(&seat).is_tombstone());
    assert!(crate::relay::record::locals(seat.paths.cache(), plus(6)).is_empty());
}

#[test]
fn upkeep_ignores_a_wipe_older_than_the_consent() {
    let seat = seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(10)));
    others_file(&seat, "dev-b", &Record::tombstone(plus(2), Some(plus(-10))));
    let said = Consent {
        since: plus(5),
        ..consent(&[REPO_A])
    };
    assert_eq!(
        upkeep(&seat.paths, Some(&said), "dev-a", plus(11)),
        Upkept::On
    );
    assert_eq!(mine(&seat).rows.len(), 1);
}

#[test]
fn what_travels_never_holds_a_path_a_url_a_host_or_the_repo_name() {
    let seat = seat();
    let mut one = local("github.com/acme-corp/secret-repo", "feat/x", plus(0));
    one.folder = "C:\\Users\\me\\code\\secret-repo".into();
    keep(seat.paths.cache(), "s1", &one);
    rebuild(
        &seat.paths,
        "dev-a",
        &consent(&["github.com/acme-corp/secret-repo"]),
        plus(1),
    );
    let said = std::fs::read_to_string(own_file(&seat.paths, "dev-a").unwrap()).unwrap();
    for leak in [
        "acme", "secret", "github", "http", "://", "C:", "Users", "\\\\",
    ] {
        assert!(!said.contains(leak), "{leak}: {said}");
    }
}

#[test]
fn at_the_hooks_pace_a_new_last_word_two_minutes_later_does_not_rewrite() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    super::rebuild(&seat.paths, "dev-a", &said, plus(1), Pace::Hooks);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(2)));
    super::rebuild(&seat.paths, "dev-a", &said, plus(3), Pace::Hooks);
    assert_eq!(mine(&seat).written, plus(1));
    assert_eq!(mine(&seat).rows[0].last, plus(0));
}

#[test]
fn at_the_person_pace_a_new_last_word_two_minutes_later_rewrites() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    super::rebuild(&seat.paths, "dev-a", &said, plus(1), Pace::Person);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(2)));
    super::rebuild(&seat.paths, "dev-a", &said, plus(3), Pace::Person);
    assert_eq!(mine(&seat).written, plus(3));
    assert_eq!(mine(&seat).rows[0].last, plus(2));
}

#[test]
fn at_the_person_pace_nothing_changed_does_not_rewrite() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    super::rebuild(&seat.paths, "dev-a", &said, plus(1), Pace::Person);
    super::rebuild(&seat.paths, "dev-a", &said, plus(3), Pace::Person);
    assert_eq!(mine(&seat).written, plus(1));
}

#[test]
fn upkeep_at_the_person_pace_also_rewrites_on_a_new_last_word() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    super::upkeep(&seat.paths, Some(&said), "dev-a", plus(1), Pace::Person);
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(2)));
    super::upkeep(&seat.paths, Some(&said), "dev-a", plus(3), Pace::Person);
    assert_eq!(mine(&seat).written, plus(3));
}

#[test]
fn without_a_segment_of_this_computer_nothing_is_written() {
    let seat = bare_seat();
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(0)));
    assert!(!super::rebuild(
        &seat.paths,
        "dev-a",
        &consent(&[REPO_A]),
        plus(1),
        Pace::Person
    ));
    assert!(!lay_down(&seat.paths, "dev-a", Some(plus(1)), plus(2)));
    assert!(!own_file(&seat.paths, "dev-a").unwrap().exists());
    assert_eq!(upkeep(&seat.paths, None, "dev-a", plus(3)), Upkept::Off);
    assert!(!own_file(&seat.paths, "dev-a").unwrap().exists());
}

#[test]
fn a_wipe_stays_in_the_record_when_it_is_turned_on_again_and_rows_are_written() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    assert!(lay_down(&seat.paths, "dev-a", Some(plus(1)), plus(2)));
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(3)));
    rebuild(&seat.paths, "dev-a", &said, plus(4));
    let record = mine(&seat);
    assert!(!record.is_tombstone());
    assert_eq!(record.rows.len(), 1);
    assert_eq!(record.wiped_all, Some(plus(1)));
}

#[test]
fn a_wipe_older_than_fourteen_days_is_not_carried_over() {
    let seat = seat();
    let said = consent(&[REPO_A]);
    let old = plus(-60 * 24 * 20);
    assert!(lay_down(&seat.paths, "dev-a", Some(old), old));
    keep(seat.paths.cache(), "s1", &local(REPO_A, "main", plus(3)));
    rebuild(&seat.paths, "dev-a", &said, plus(4));
    assert_eq!(
        own(&seat.paths, "dev-a", plus(5)).and_then(|one| one.wiped_all),
        None
    );
}

#[test]
fn a_wipe_three_minutes_before_since_still_applies_and_ten_does_not() {
    let seat = seat();
    others_file(&seat, "dev-b", &Record::tombstone(plus(10), Some(plus(7))));
    assert_eq!(
        wiped_elsewhere(&seat.paths, "dev-a", plus(10), plus(20)),
        Some(("dev-b".into(), plus(7)))
    );
    assert_eq!(
        wiped_elsewhere(&seat.paths, "dev-a", plus(17), plus(20)),
        None
    );
}
