use super::*;
use crate::applying::Named;
use crate::event::{DeviceId, Event, Op, TaskPatch};
use crate::model::{LogEntry, Step};

fn id(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn at(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_760_000_000 + second).unwrap()
}

fn touched(who: &str, second: i64, task: TaskId) -> Event {
    Event::new(
        id(who),
        at(second),
        Op::TaskUpdate {
            id: task,
            d: TaskPatch::default(),
        },
    )
}

fn open_task(state: &mut State, title: &str) -> TaskId {
    let task = TaskId::generate();
    state.tasks.insert(task, Task::new(task, title, "a0"));
    task
}

fn kept_for(state: &mut State, task: TaskId, file: &str) -> Ulid {
    let doc = Ulid::generate();
    let kept: crate::model::Kept = serde_json::from_value(serde_json::json!({
        "id": doc.to_string(),
        "file": file,
        "order": "a0",
        "task_of": task.to_string(),
    }))
    .unwrap();
    state.docs.insert(doc, kept);
    doc
}

fn two_agents_on_two_computers() -> State {
    let mut state = State::default();
    for agent in ["agent_a", "agent_b"] {
        state.assistants.insert(id(agent));
    }
    state.hosts.insert(id("agent_a"), id("pc_one"));
    state.hosts.insert(id("agent_b"), id("pc_two"));
    state.devices.insert(id("pc_one"));
    state.devices.insert(id("pc_two"));
    state.named.insert(
        id("pc_two"),
        Named {
            name: "Studio".into(),
            os: None,
        },
    );
    state
}

#[test]
fn the_newest_task_each_agent_touched_comes_first_across_computers() {
    let mut state = two_agents_on_two_computers();
    let (one, two, three) = (
        open_task(&mut state, "One"),
        open_task(&mut state, "Two"),
        open_task(&mut state, "Three"),
    );
    let events = [
        touched("agent_a", 30, three),
        touched("agent_b", 20, two),
        touched("agent_a", 10, one),
    ];

    let left = open_tasks_left(&state, events.iter(), 10);

    let tasks: Vec<TaskId> = left.iter().map(|one| one.task).collect();
    assert_eq!(tasks, vec![three, two, one], "{left:?}");
    assert_eq!(left[1].by, id("agent_b"));
    assert_eq!(left[0].at, at(30));
}

#[test]
fn a_task_is_listed_once_by_its_newest_write_and_at_most_stops_the_list() {
    let mut state = two_agents_on_two_computers();
    let (one, two, three) = (
        open_task(&mut state, "One"),
        open_task(&mut state, "Two"),
        open_task(&mut state, "Three"),
    );
    let events = [
        touched("agent_b", 40, one),
        touched("agent_a", 30, two),
        touched("agent_a", 20, one),
        touched("agent_a", 10, three),
    ];

    let all = open_tasks_left(&state, events.iter(), 10);
    let two_only = open_tasks_left(&state, events.iter(), 2);

    assert_eq!(all.len(), 3, "{all:?}");
    assert_eq!(all[0].task, one);
    assert_eq!(all[0].by, id("agent_b"));
    assert_eq!(all[0].at, at(40));
    assert_eq!(two_only.len(), 2);
    assert_eq!(two_only[1].task, two);
    assert!(open_tasks_left(&state, events.iter(), 0).is_empty());
}

#[test]
fn closed_hidden_dropped_resolved_and_person_tasks_are_never_left() {
    let mut state = two_agents_on_two_computers();
    let open = open_task(&mut state, "Open");
    let done = open_task(&mut state, "Done");
    let hidden = open_task(&mut state, "Hidden");
    let dropped = open_task(&mut state, "Dropped");
    let resolved = open_task(&mut state, "Resolved");
    let person = open_task(&mut state, "Person");
    let gone = TaskId::generate();
    state.tasks.get_mut(&done).unwrap().status = crate::model::Status::Done;
    state.tasks.get_mut(&hidden).unwrap().hidden = true;
    state.tasks.get_mut(&dropped).unwrap().status = crate::model::Status::Dropped;
    state.tasks.get_mut(&resolved).unwrap().resolved = Some(crate::model::Resolved {
        at: at(1),
        by: id("agent_a"),
        entry: Ulid::generate(),
        via: None,
        drop: false,
        branch: None,
        pr: None,
    });
    state.tasks.get_mut(&person).unwrap().for_person = true;
    let events: Vec<Event> = [done, hidden, dropped, resolved, person, gone, open]
        .into_iter()
        .enumerate()
        .map(|(n, task)| touched("agent_a", n as i64, task))
        .collect();

    let left = open_tasks_left(&state, events.iter(), 10);

    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].task, open);
}

#[test]
fn what_a_person_or_an_unknown_device_wrote_is_not_an_agent_leaving_work() {
    let mut state = two_agents_on_two_computers();
    let task = open_task(&mut state, "Mine");
    let events = [touched("pc_one", 5, task), touched("stranger", 6, task)];

    assert!(open_tasks_left(&state, events.iter(), 10).is_empty());
}

#[test]
fn an_agent_write_still_counts_when_a_person_wrote_after_it() {
    let mut state = two_agents_on_two_computers();
    let task = open_task(&mut state, "Shared");
    let events = [touched("pc_one", 50, task), touched("agent_a", 5, task)];

    let left = open_tasks_left(&state, events.iter(), 10);

    assert_eq!(left.len(), 1);
    assert_eq!(left[0].at, at(5));
}

#[test]
fn writing_the_document_of_a_task_counts_as_touching_the_task() {
    let mut state = two_agents_on_two_computers();
    let task = open_task(&mut state, "With a page");
    let doc = kept_for(&mut state, task, "dev_a-1");
    let other = Ulid::generate();
    let loose: crate::model::Kept = serde_json::from_value(serde_json::json!({
        "id": other.to_string(), "file": "dev_a-2", "order": "a1",
    }))
    .unwrap();
    state.docs.insert(other, loose);
    let events = [
        Event::new(id("agent_b"), at(9), Op::DocArchive { id: other }),
        Event::new(id("agent_b"), at(8), Op::DocArchive { id: doc }),
        Event::new(
            id("agent_b"),
            at(7),
            Op::DocArchive {
                id: Ulid::generate(),
            },
        ),
    ];

    let left = open_tasks_left(&state, events.iter(), 10);

    assert_eq!(left.len(), 1, "{left:?}");
    assert_eq!(left[0].task, task);
    assert_eq!(left[0].at, at(8));
    assert_eq!(left[0].by, id("agent_b"));
}

#[test]
fn the_client_an_agent_spoke_through_travels_with_the_leaving() {
    let mut state = two_agents_on_two_computers();
    let task = open_task(&mut state, "Via");
    let mut event = touched("agent_a", 3, task);
    event.via = Some("claude-code".into());

    let left = open_tasks_left(&state, [event].iter(), 10);

    assert_eq!(left[0].via.as_deref(), Some("claude-code"));
}

#[test]
fn events_that_name_no_task_are_skipped() {
    let mut state = two_agents_on_two_computers();
    let task = open_task(&mut state, "Quiet");
    let events = [
        Event::new(
            id("agent_a"),
            at(9),
            Op::DocArchive {
                id: Ulid::generate(),
            },
        ),
        touched("agent_a", 1, task),
    ];

    let left = open_tasks_left(&state, events.iter(), 10);

    assert_eq!(left.len(), 1);
}

#[test]
fn events_are_read_from_every_agent_newest_first_and_never_from_other_devices() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let task = TaskId::generate();
    for (who, second) in [
        ("agent_a", 10),
        ("agent_b", 30),
        ("agent_a", 50),
        ("pc_one", 40),
    ] {
        let mut store = crate::store::Store::open(paths.store(), id(who)).unwrap();
        store.append_event(&touched(who, second, task)).unwrap();
    }
    let agents: BTreeSet<DeviceId> = [id("agent_a"), id("agent_b")].into();

    let found = agents_events_newest_first(&paths, &agents);

    let order: Vec<(String, jiff::Timestamp)> = found
        .iter()
        .map(|one| (one.device.0.clone(), one.timestamp))
        .collect();
    assert_eq!(
        order,
        vec![
            ("agent_a".to_string(), at(50)),
            ("agent_b".to_string(), at(30)),
            ("agent_a".to_string(), at(10)),
        ]
    );
}

#[test]
fn an_agent_with_no_store_yet_adds_nothing() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let agents: BTreeSet<DeviceId> = [id("never_wrote")].into();

    assert!(agents_events_newest_first(&paths, &agents).is_empty());
    assert!(agents_events_newest_first(&paths, &BTreeSet::new()).is_empty());
}

#[test]
fn the_agent_here_and_an_agent_hosted_on_this_machine_are_here() {
    let mut state = two_agents_on_two_computers();
    let (agent, machine) = (id("agent_a"), id("pc_one"));
    state.hosts.insert(id("agent_c"), id("pc_one"));
    let here = Here {
        agent: Some(&agent),
        machine: Some(&machine),
    };

    assert_eq!(here.computer(&state, &id("agent_a")), Computer::Here);
    assert_eq!(here.computer(&state, &id("agent_c")), Computer::Here);
}

#[test]
fn an_agent_on_another_computer_is_named_by_its_host_or_unknown() {
    let mut state = two_agents_on_two_computers();
    state.hosts.insert(id("agent_d"), id("pc_nameless"));
    let (agent, machine) = (id("agent_a"), id("pc_one"));
    let here = Here {
        agent: Some(&agent),
        machine: Some(&machine),
    };

    assert_eq!(
        here.computer(&state, &id("agent_b")),
        Computer::Named("Studio".into())
    );
    assert_eq!(here.computer(&state, &id("agent_d")), Computer::Unknown);
    assert_eq!(
        here.computer(&state, &id("no_host_at_all")),
        Computer::Unknown
    );
}

#[test]
fn with_only_the_machine_or_only_the_agent_known_here_is_still_found() {
    let state = two_agents_on_two_computers();
    let machine = id("pc_one");
    let agent = id("agent_a");
    let by_machine = Here {
        agent: None,
        machine: Some(&machine),
    };
    let by_agent = Here {
        agent: Some(&agent),
        machine: None,
    };
    let neither = Here {
        agent: None,
        machine: None,
    };

    assert_eq!(by_machine.computer(&state, &id("agent_a")), Computer::Here);
    assert_eq!(by_agent.computer(&state, &id("agent_a")), Computer::Here);
    assert_eq!(
        by_agent.computer(&state, &id("agent_b")),
        Computer::Named("Studio".into())
    );
    assert_ne!(neither.computer(&state, &id("agent_a")), Computer::Here);
}

#[test]
fn another_computer_exists_only_when_a_person_device_besides_this_one_does() {
    let mut state = State::default();
    let machine = id("pc_one");
    let here = Here {
        agent: None,
        machine: Some(&machine),
    };
    let nowhere = Here {
        agent: None,
        machine: None,
    };
    state.devices.insert(id("pc_one"));
    assert!(!here.another_computer(&state));

    state.devices.insert(id("pc_two"));
    assert!(here.another_computer(&state));
    assert!(!nowhere.another_computer(&state));

    state.dropped.insert(id("pc_two"));
    assert!(!here.another_computer(&state));
    state.dropped.clear();

    state.assistants.insert(id("pc_two"));
    assert!(!here.another_computer(&state));
}

#[test]
fn another_computer_is_seen_through_hosts_and_names_too() {
    let mut state = State::default();
    let machine = id("pc_one");
    let here = Here {
        agent: None,
        machine: Some(&machine),
    };
    state.hosts.insert(id("agent_x"), id("pc_one"));
    assert!(!here.another_computer(&state));

    state.hosts.insert(id("agent_y"), id("pc_far"));
    assert!(here.another_computer(&state));
    state.hosts.remove(&id("agent_y"));

    state.named.insert(
        id("pc_far"),
        Named {
            name: "Far".into(),
            os: None,
        },
    );
    assert!(here.another_computer(&state));
}

#[test]
fn another_computer_knows_this_one_through_the_agent_host() {
    let mut state = State::default();
    let agent = id("agent_a");
    let here = Here {
        agent: Some(&agent),
        machine: None,
    };
    state.hosts.insert(id("agent_a"), id("pc_one"));
    state.devices.insert(id("pc_one"));
    assert!(!here.another_computer(&state));
    state.devices.insert(id("pc_two"));
    assert!(here.another_computer(&state));
}

#[test]
fn the_state_is_the_section_of_the_task_page_and_only_when_it_was_written() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut state = State::default();
    let task = open_task(&mut state, "Paged");
    kept_for(&mut state, task, "dev_a-3");
    std::fs::write(
        paths.docs().join("dev_a-3.md"),
        "## Steps\n\n## State\n\nAlmost there.\nOne left.\n\n## Notes\n",
    )
    .unwrap();

    assert_eq!(state_of(&paths, &state, &state.tasks[&task]), None);

    state.tasks.get_mut(&task).unwrap().stated_at = Some(at(1));
    let said = state_of(&paths, &state, &state.tasks[&task]);
    assert_eq!(said.as_deref(), Some("Almost there.\nOne left."));
}

#[test]
fn an_empty_or_missing_state_reads_as_none() {
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    let mut state = State::default();
    let task = open_task(&mut state, "Blank");
    state.tasks.get_mut(&task).unwrap().stated_at = Some(at(1));
    assert_eq!(state_of(&paths, &state, &state.tasks[&task]), None);

    kept_for(&mut state, task, "dev_a-4");
    assert_eq!(state_of(&paths, &state, &state.tasks[&task]), None);

    std::fs::write(
        paths.docs().join("dev_a-4.md"),
        "## State\n\n   \n\n## Notes\n",
    )
    .unwrap();
    assert_eq!(state_of(&paths, &state, &state.tasks[&task]), None);
}

fn note(second: i64, by: &str) -> LogEntry {
    LogEntry {
        id: Ulid::generate(),
        at: at(second),
        tz: None,
        body: "a note".into(),
        by: Some(id(by)),
        via: None,
        replaces: None,
    }
}

#[test]
fn a_state_is_stale_once_steps_moved_or_a_later_note_came_from_someone_else() {
    let mut task = Task::new(TaskId::generate(), "Old", "a0");
    assert!(!stale(&task));

    task.stated_at = Some(at(100));
    task.stated_by = Some(id("agent_a"));
    assert!(!stale(&task));

    task.log.push(note(50, "agent_b"));
    assert!(!stale(&task));
    task.log.push(note(105, "agent_a"));
    assert!(!stale(&task));
    task.log.push(note(105, "agent_b"));
    assert!(stale(&task));

    task.log.clear();
    task.steps_moved_at = Some(at(90));
    assert!(!stale(&task));
    task.steps_moved_at = Some(at(101));
    assert!(stale(&task));
}

#[test]
fn the_next_step_is_the_first_one_neither_ticked_nor_said_done() {
    let mut task = Task::new(TaskId::generate(), "Steps", "a0");
    assert_eq!(next_step(&task), None);
    let step = |text: &str, done: bool, said: bool| Step {
        id: Ulid::generate(),
        text: text.into(),
        done,
        order: "a0".into(),
        by_agent: false,
        said,
    };
    task.steps = vec![
        step("first", true, false),
        step("second", false, true),
        step("  third  ", false, false),
        step("fourth", false, false),
    ];

    assert_eq!(next_step(&task), Some("third"));
    task.steps[2].done = true;
    task.steps[3].done = true;
    assert_eq!(next_step(&task), None);
}
