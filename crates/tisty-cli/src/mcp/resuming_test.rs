use super::*;
use tisty_core::event::TaskAdd;
#[cfg(tisty_flag = "relay")]
use tisty_core::relay::agents_events_newest_first;
use tisty_core::relay::open_tasks_left;

#[test]
fn a_page_cut_between_events_stamped_alike_resumes_before_the_first_left_out() {
    let at: jiff::Timestamp = "2026-11-11T12:00:00Z".parse().unwrap();
    let phone = DeviceId("phone".into());
    let log: Vec<Event> = (0..=MOVED_SHOWN)
        .map(|n| {
            let add = TaskAdd::new(format!("chore {n}"), "a0");
            let mut one = Event::new(
                phone.clone(),
                at,
                Op::TaskAdd {
                    id: Ulid::generate(),
                    d: add,
                },
            );
            one.seq = n as u64;
            one
        })
        .collect();
    let state = State::replay(&log);
    let since = Since::At("2026-11-11T11:00:00Z".parse().unwrap());

    let moved = moved_since(
        &state,
        &log,
        Asked {
            since: &since,
            mine_too: true,
            seen: Seen::new(),
        },
        &DeviceId("laptop".into()),
        "2026-11-11".parse().unwrap(),
    );

    assert!(moved.cut());
    assert!(
        moved.resume.unwrap() < at,
        "the first left out shares its stamp with those shown, so the cursor stands before it"
    );
}

fn at(clock: &str) -> jiff::Timestamp {
    format!("2026-11-11T{clock}:00Z").parse().unwrap()
}

fn joined(device: &str, kind: tisty_core::event::DeviceKind) -> Event {
    let d = DeviceId(device.into());
    Event::new(
        d.clone(),
        at("08:00"),
        Op::DeviceJoin {
            d,
            k: Some(kind),
            p: None,
        },
    )
}

fn filed(device: &str, clock: &str, id: TaskId, for_person: bool) -> Event {
    let mut add = TaskAdd::new("a task", "a0");
    add.for_person = for_person;
    Event::new(
        DeviceId(device.into()),
        at(clock),
        Op::TaskAdd { id, d: add },
    )
}

fn noted(device: &str, via: Option<&str>, clock: &str, id: TaskId) -> Event {
    let mut one = Event::new(
        DeviceId(device.into()),
        at(clock),
        Op::TaskLog {
            id,
            d: tisty_core::event::LogAdd::new(Ulid::generate(), "a note"),
        },
    );
    one.via = via.map(str::to_string);
    one
}

fn newest_first(mut log: Vec<Event>) -> (State, Vec<Event>) {
    let state = State::replay(&log);
    log.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    (state, log)
}

fn agents_log() -> (Vec<Event>, [TaskId; 3]) {
    let ids = [Ulid::generate(), Ulid::generate(), Ulid::generate()];
    let log = vec![
        joined("laptop", tisty_core::event::DeviceKind::Machine),
        joined("agent_a", tisty_core::event::DeviceKind::Agent),
        joined("agent_b", tisty_core::event::DeviceKind::Agent),
        filed("laptop", "08:30", ids[0], false),
        filed("laptop", "08:31", ids[1], false),
        filed("laptop", "08:32", ids[2], false),
        noted("agent_a", Some("claude-code"), "10:00", ids[0]),
        noted("agent_b", Some("codex"), "11:00", ids[1]),
        noted("agent_a", None, "12:00", ids[2]),
    ];
    (log, ids)
}

#[test]
fn open_tasks_left_by_several_agents_come_newest_first_with_their_client_and_device() {
    let (log, ids) = agents_log();
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    let seen: Vec<_> = left
        .iter()
        .map(|one| (one.task, one.via.as_deref(), one.by.0.as_str()))
        .collect();
    assert_eq!(
        seen,
        vec![
            (ids[2], None, "agent_a"),
            (ids[1], Some("codex"), "agent_b"),
            (ids[0], Some("claude-code"), "agent_a"),
        ]
    );
    assert_eq!(left[1].at, at("11:00"));
}

#[test]
fn open_tasks_left_stop_at_the_number_asked() {
    let (log, ids) = agents_log();
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 2);

    assert_eq!(
        left.iter().map(|one| one.task).collect::<Vec<_>>(),
        vec![ids[2], ids[1]]
    );
}

#[test]
fn a_task_touched_twice_is_listed_once_at_its_newest_write() {
    let (mut log, ids) = agents_log();
    log.push(noted("agent_b", Some("codex"), "13:00", ids[0]));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert_eq!(left[0].task, ids[0]);
    assert_eq!(left[0].via.as_deref(), Some("codex"));
    assert_eq!(left[0].by.0, "agent_b");
}

#[test]
fn what_the_person_wrote_is_not_a_task_an_agent_left() {
    let (mut log, ids) = agents_log();
    log.push(noted("laptop", None, "14:00", ids[0]));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert_eq!(left[0].task, ids[2]);
    assert_eq!(left[2].task, ids[0]);
    assert_eq!(left[2].by.0, "agent_a");
}

#[test]
fn a_task_for_the_person_is_never_left_to_an_agent() {
    let (mut log, _) = agents_log();
    let theirs = Ulid::generate();
    log.push(filed("laptop", "09:00", theirs, true));
    log.push(noted("agent_a", Some("claude-code"), "15:00", theirs));
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(left.len(), 3);
    assert!(left.iter().all(|one| one.task != theirs));
}

#[test]
fn a_task_the_person_closed_is_not_left_open() {
    let (mut log, ids) = agents_log();
    let mut done = Event::new(
        DeviceId("laptop".into()),
        at("16:00"),
        Op::TaskDone {
            id: ids[1],
            filled: false,
        },
    );
    done.seq = 1;
    log.push(done);
    let (state, log) = newest_first(log);

    let left = open_tasks_left(&state, log.iter(), 10);

    assert_eq!(
        left.iter().map(|one| one.task).collect::<Vec<_>>(),
        vec![ids[2], ids[0]]
    );
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_agents_events_are_the_newest_of_every_agent_merged() {
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths::new(dir.path().join("data"), dir.path().join("config"));
    let (log, ids) = agents_log();
    for device in ["laptop", "agent_a", "agent_b"] {
        let mut store = tisty_core::Store::open(paths.store(), DeviceId(device.into())).unwrap();
        for one in log.iter().filter(|one| one.device.0 == device) {
            store
                .append_batch_tagged(vec![one.op.clone()], false, false)
                .unwrap();
        }
    }
    let on_disk = tisty_core::store::read_all(paths.store()).unwrap();
    let state = State::replay(&on_disk);

    let merged = agents_events_newest_first(&paths, &state.assistants);

    assert!(!merged.is_empty());
    assert!(merged.iter().all(|one| one.device.0.starts_with("agent_")));
    assert!(
        merged
            .windows(2)
            .all(|pair| pair[0].sort_key() >= pair[1].sort_key())
    );
    let touched: Vec<_> = open_tasks_left(&state, merged.iter(), 10)
        .into_iter()
        .map(|one| one.task)
        .collect();
    assert_eq!(touched.len(), 3, "{ids:?}");
}
