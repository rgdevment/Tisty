use super::*;
use crate::event::TaskAdd;
use crate::relay::record::format::Record;
use crate::relay::record::local::{Git, Local};
use crate::{DeviceId, Op, Store};
use jiff::SignedDuration;

const REPO: &str = "github.com/a/b";

struct Seat {
    _dir: tempfile::TempDir,
    paths: Paths,
    store: String,
}

fn seat() -> Seat {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
    let store = crate::store::identity(paths.store()).unwrap();
    Seat {
        _dir: dir,
        paths,
        store,
    }
}

fn now() -> Timestamp {
    Timestamp::now()
}

fn ago(minutes: i64) -> Timestamp {
    now() - SignedDuration::from_mins(minutes)
}

fn config(seat: &Seat, device: Option<&str>, relay: Option<(Timestamp, &[&str], &[&str])>) {
    let mut text = String::new();
    if let Some(device) = device {
        text.push_str(&format!("device_id = \"{device}\"\n"));
    }
    if let Some((since, sends, left_out)) = relay {
        let list = |items: &[&str]| {
            items
                .iter()
                .map(|one| format!("\"{one}\""))
                .collect::<Vec<_>>()
                .join(", ")
        };
        text.push_str(&format!(
            "[relay]\nsince = \"{since}\"\nsends = [{}]\nleft_out = [{}]\n",
            list(sends),
            list(left_out)
        ));
    }
    std::fs::create_dir_all(seat.paths.config()).unwrap();
    std::fs::write(seat.paths.config_file(), text).unwrap();
}

fn local(folder: &str, branch: &str, last: Timestamp) -> Local {
    let mut one = Local::fresh(folder, last);
    one.origin = Some(REPO.into());
    one.client = Some("claude-code".into());
    one.git = Some(Git {
        branch: Some(branch.into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 3,
        ahead: 2,
        behind: 0,
        upstream: Upstream::Set,
    });
    one.checked = Some(last);
    one
}

fn row(seat: &Seat, branch: &str, last: Timestamp, task: Option<String>) -> Row {
    Row {
        repo: crate::relay::record::key(&seat.store, REPO).unwrap(),
        branch: Some(branch.into()),
        commit: Some("bbbbbbb".into()),
        uncommitted: 1,
        ahead: 0,
        behind: 0,
        upstream: Upstream::Set,
        client: Some("codex".into()),
        task,
        checked: last,
        last,
        ended: Some(last),
    }
}

fn record(rows: Vec<Row>, written: Timestamp) -> Record {
    Record {
        relay: crate::relay::record::VERSION,
        written,
        rows,
        off: false,
        wiped_all: None,
    }
}

fn other_lays(seat: &Seat, device: &str, record: &Record) {
    assert!(crate::relay::record::written(
        &travel::own_file(&seat.paths, device).unwrap(),
        &record.bytes()
    ));
}

fn state_with(seat: &Seat, title: &str, named: Option<(&str, &str)>) -> (State, TaskId) {
    let id = ulid::Ulid::generate();
    let mut store = Store::open(seat.paths.store(), DeviceId("dev-z".into())).unwrap();
    store
        .append(Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        })
        .unwrap();
    if let Some((device, name)) = named {
        let mut theirs = Store::open(seat.paths.store(), DeviceId(device.into())).unwrap();
        theirs
            .append(Op::DeviceNamed {
                d: DeviceId(device.into()),
                name: name.into(),
                os: None,
            })
            .unwrap();
    }
    (
        State::replay(&crate::store::read_all(seat.paths.store()).unwrap()),
        id,
    )
}

#[test]
fn with_the_switch_off_nothing_is_kept_or_recent() {
    let seat = seat();
    config(&seat, Some("dev-a"), None);
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(1)));
    let state = State::default();
    assert_eq!(kept(&seat.paths, &state), Kept::default());
    assert!(recent(&seat.paths, &state).is_empty());
}

#[test]
fn without_a_device_id_nothing_is_kept_even_if_the_switch_is_on() {
    let seat = seat();
    config(&seat, None, Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(1)));
    assert_eq!(kept(&seat.paths, &State::default()), Kept::default());
    assert_eq!(stirred(&seat.paths), None);
}

#[test]
fn what_this_computer_did_is_here_with_its_folder_and_whether_it_travels() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(1)));
    let held = kept(&seat.paths, &State::default());
    assert!(held.on);
    assert_eq!(held.here.len(), 1);
    let one = &held.here[0];
    assert_eq!(one.computer, Computer::Here);
    assert_eq!(one.folder.as_deref(), Some(std::path::Path::new("/work")));
    assert_eq!(one.repo_name.as_deref(), Some(REPO));
    assert_eq!(one.uncommitted, 3);
    assert!(one.travels);
    assert!(held.elsewhere.is_empty());
    assert_eq!(held.sends, [REPO]);
}

#[test]
fn two_sessions_in_one_folder_and_branch_show_one_line() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(2)));
    crate::relay::record::keep(seat.paths.cache(), "s2", &local("/work", "main", ago(1)));
    crate::relay::record::keep(seat.paths.cache(), "s3", &local("/work", "other", ago(1)));
    assert_eq!(kept(&seat.paths, &State::default()).here.len(), 2);
}

#[test]
fn rows_from_another_computer_carry_its_name_or_stay_unknown() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    let (state, _) = state_with(&seat, "algo", Some(("dev-b", "Laptop")));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "main", ago(5), None)], ago(5)),
    );
    other_lays(
        &seat,
        "dev-c",
        &record(vec![row(&seat, "feat/z", ago(4), None)], ago(4)),
    );
    let held = kept(&seat.paths, &state);
    assert_eq!(held.elsewhere.len(), 2);
    assert_eq!(held.elsewhere[0].computer, Computer::Unknown);
    assert_eq!(held.elsewhere[1].computer, Computer::Named("Laptop".into()));
    assert!(
        held.elsewhere
            .iter()
            .all(|one| one.folder.is_none() && one.travels)
    );
}

#[test]
fn a_task_that_is_not_in_the_state_is_not_named() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    let (state, known) = state_with(&seat, "algo", Some(("dev-b", "Laptop")));
    let unknown = ulid::Ulid::generate().to_string();
    other_lays(
        &seat,
        "dev-b",
        &record(
            vec![
                row(&seat, "a", ago(5), Some(unknown)),
                row(&seat, "b", ago(6), Some(known.to_string())),
            ],
            ago(5),
        ),
    );
    let held = kept(&seat.paths, &state);
    assert_eq!(held.elsewhere[0].task, None);
    assert_eq!(held.elsewhere[1].task, Some(known));
}

#[test]
fn a_tombstone_from_another_computer_shows_nothing() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    other_lays(&seat, "dev-b", &Record::tombstone(ago(5), None));
    assert!(kept(&seat.paths, &State::default()).elsewhere.is_empty());
}

#[test]
fn records_written_before_the_newest_wipe_are_ignored() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "old", ago(300), None)], ago(300)),
    );
    other_lays(
        &seat,
        "dev-d",
        &record(vec![row(&seat, "new", ago(5), None)], ago(5)),
    );
    other_lays(&seat, "dev-c", &Record::tombstone(ago(100), Some(ago(120))));
    let held = kept(&seat.paths, &State::default());
    assert!(held.on);
    let branches: Vec<_> = held
        .elsewhere
        .iter()
        .map(|one| one.branch.clone())
        .collect();
    assert_eq!(branches, [Some("new".to_string())]);
}

#[test]
fn a_wipe_after_since_turns_everything_off_for_this_reader() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(1)));
    other_lays(&seat, "dev-c", &Record::tombstone(ago(10), Some(ago(11))));
    assert_eq!(kept(&seat.paths, &State::default()), Kept::default());
}

#[test]
fn a_wipe_older_than_since_does_not_hide_what_came_after() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    other_lays(&seat, "dev-c", &Record::tombstone(ago(100), Some(ago(120))));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "main", ago(5), None)], ago(5)),
    );
    assert_eq!(kept(&seat.paths, &State::default()).elsewhere.len(), 1);
}

#[test]
fn pending_lists_the_origins_seen_but_neither_sent_nor_left_out() {
    let seat = seat();
    config(
        &seat,
        Some("dev-a"),
        Some((ago(60), &["github.com/a/sent"], &["github.com/x"])),
    );
    let seen = |session: &str, origin: &str| {
        let mut one = local(&format!("/{session}"), "main", ago(1));
        one.origin = Some(origin.into());
        crate::relay::record::keep(seat.paths.cache(), session, &one);
    };
    seen("s1", "github.com/a/sent");
    seen("s2", "github.com/x/out");
    seen("s3", "github.com/b/new");
    seen("s4", "github.com/b/new");
    seen("s5", "github.com/a/pending");
    let held = kept(&seat.paths, &State::default());
    assert_eq!(held.pending, ["github.com/a/pending", "github.com/b/new"]);
    assert_eq!(held.left_out, ["github.com/x"]);
    let travels: Vec<bool> = held
        .here
        .iter()
        .filter(|one| one.repo_name.as_deref() == Some("github.com/a/sent"))
        .map(|one| one.travels)
        .collect();
    assert_eq!(travels, [true]);
}

#[test]
fn recent_joins_here_and_elsewhere_newest_first() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(3)));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "x", ago(2), None)], ago(2)),
    );
    let all = recent(&seat.paths, &State::default());
    assert_eq!(all.len(), 2);
    assert!(all[0].last >= all[1].last);
    assert_eq!(all[0].computer, Computer::Unknown);
}

#[test]
fn an_elsewhere_row_borrows_the_repo_name_of_a_local_one_with_the_same_key() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(3)));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "x", ago(2), None)], ago(2)),
    );
    let held = kept(&seat.paths, &State::default());
    assert_eq!(held.elsewhere[0].repo_name.as_deref(), Some(REPO));
}

#[test]
fn stirred_follows_the_own_file_of_this_computer() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    assert_eq!(stirred(&seat.paths), None);
    other_lays(&seat, "dev-a", &Record::tombstone(ago(1), None));
    assert!(stirred(&seat.paths).is_some());
}

#[test]
fn what_a_reader_sees_never_holds_a_path_for_rows_from_elsewhere() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "main", ago(2), None)], ago(2)),
    );
    let said = serde_json::to_string(&kept(&seat.paths, &State::default())).unwrap();
    assert!(said.contains("\"folder\":null"), "{said}");
}

#[test]
fn heard_far_changes_when_another_computers_file_changes_and_ignores_the_own() {
    let seat = seat();
    assert_eq!(heard_far(&seat.paths), 0);
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    let empty = heard_far(&seat.paths);
    other_lays(&seat, "dev-a", &Record::tombstone(ago(1), None));
    assert_eq!(heard_far(&seat.paths), empty);
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "main", ago(2), None)], ago(2)),
    );
    let one = heard_far(&seat.paths);
    assert_ne!(one, empty);
    assert_eq!(heard_far(&seat.paths), one);
    other_lays(&seat, "dev-b", &Record::tombstone(ago(1), None));
    assert_ne!(heard_far(&seat.paths), one);
}

#[test]
fn the_computer_is_said_as_a_kind_and_a_name() {
    let seat = seat();
    config(&seat, Some("dev-a"), Some((ago(60), &[REPO], &[])));
    let (state, _) = state_with(&seat, "algo", Some(("dev-b", "Laptop")));
    other_lays(
        &seat,
        "dev-b",
        &record(vec![row(&seat, "main", ago(5), None)], ago(5)),
    );
    other_lays(
        &seat,
        "dev-c",
        &record(vec![row(&seat, "x", ago(4), None)], ago(4)),
    );
    crate::relay::record::keep(seat.paths.cache(), "s1", &local("/work", "main", ago(1)));
    let said = serde_json::to_value(kept(&seat.paths, &state)).unwrap();
    assert_eq!(
        said["here"][0]["computer"],
        serde_json::json!({"kind": "here"})
    );
    let kinds: Vec<_> = said["elsewhere"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["computer"].clone())
        .collect();
    assert!(kinds.contains(&serde_json::json!({"kind": "named", "name": "Laptop"})));
    assert!(kinds.contains(&serde_json::json!({"kind": "unknown"})));
}
