use super::*;
use crate::applying::Named;
use crate::event::{DeviceId, Event, Op, TaskPatch};
#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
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

#[cfg(tisty_flag = "relay")]
fn note(second: i64, by: &str) -> LogEntry {
    LogEntry {
        step: None,
        id: Ulid::generate(),
        at: at(second),
        tz: None,
        body: "a note".into(),
        by: Some(id(by)),
        via: None,
        replaces: None,
    }
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_state_is_stale_once_steps_moved_or_a_later_note_came_from_someone_else() {
    let mut task = Task::new(TaskId::generate(), "Old", "a0");
    assert!(!stale(&State::default(), &task));

    task.stated_at = Some(at(100));
    task.stated_by = Some(id("agent_a"));
    assert!(!stale(&State::default(), &task));

    task.log.push(note(50, "agent_b"));
    assert!(!stale(&State::default(), &task));
    task.log.push(note(105, "agent_a"));
    assert!(!stale(&State::default(), &task));
    task.log.push(note(105, "agent_b"));
    assert!(stale(&State::default(), &task));

    task.log.clear();
    task.steps_moved_at = Some(at(90));
    assert!(!stale(&State::default(), &task));
    task.steps_moved_at = Some(at(101));
    assert!(stale(&State::default(), &task));
}

#[cfg(tisty_flag = "relay")]
#[test]
fn the_next_step_is_the_first_one_neither_ticked_nor_said_done() {
    let mut task = Task::new(TaskId::generate(), "Steps", "a0");
    assert_eq!(next_step(&State::default(), &task), None);
    let step = |text: &str, done: bool, said: bool| Step {
        dropped: None,
        paged: false,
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

    assert_eq!(next_step(&State::default(), &task), Some("third"));
    task.steps[2].done = true;
    task.steps[3].done = true;
    assert_eq!(next_step(&State::default(), &task), None);
}

#[cfg(tisty_flag = "relay")]
const HOUR: i64 = 3_600;
#[cfg(tisty_flag = "relay")]
const DAY: i64 = 24 * HOUR;

#[cfg(tisty_flag = "relay")]
fn started(state: &mut State, title: &str, done: usize, said: usize) -> TaskId {
    let task = open_task(state, title);
    let one = state.tasks.get_mut(&task).unwrap();
    one.volume.steps = done + said + 1;
    one.volume.steps_done = done;
    one.volume.steps_said = said;
    task
}

#[cfg(tisty_flag = "relay")]
fn lefts(state: &State, events: &[Event]) -> Vec<Left> {
    open_tasks_left(state, events.iter(), usize::MAX)
}

#[cfg(tisty_flag = "relay")]
fn kept_tasks(sifted: &Sifted) -> Vec<TaskId> {
    sifted
        .recent
        .iter()
        .chain(&sifted.older)
        .map(|one| one.task)
        .collect()
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_that_holds_parts_is_dropped_and_its_part_is_kept() {
    let mut state = two_agents_on_two_computers();
    let parent = started(&mut state, "Parent", 2, 0);
    let part = started(&mut state, "Part", 1, 0);
    state.tasks.get_mut(&part).unwrap().part_of = Some(parent);
    let events = [touched("agent_a", 20, part), touched("agent_a", 10, parent)];

    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);

    assert_eq!(kept_tasks(&sifted), vec![part]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_with_nothing_done_and_nothing_pending_is_dropped() {
    let mut state = two_agents_on_two_computers();
    let bare = open_task(&mut state, "Bare");
    let events = [touched("agent_a", 10, bare)];

    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);

    assert_eq!(sifted, Sifted::default());
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_ticked_step_or_a_step_said_done_keeps_a_task() {
    let mut state = two_agents_on_two_computers();
    let ticked = started(&mut state, "Ticked", 1, 0);
    let said = started(&mut state, "Said", 0, 2);
    let events = [touched("agent_a", 20, said), touched("agent_a", 10, ticked)];

    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);

    assert_eq!(kept_tasks(&sifted), vec![said, ticked]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn git_left_pending_keeps_a_task_with_nothing_done() {
    let mut state = two_agents_on_two_computers();
    let bare = open_task(&mut state, "Bare");
    let other = open_task(&mut state, "Other bare");
    let events = [touched("agent_a", 20, other), touched("agent_a", 10, bare)];

    let sifted = sift(&state, lefts(&state, &events), at(30), |one| {
        one.task == bare
    });

    assert_eq!(kept_tasks(&sifted), vec![bare]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_state_said_within_a_day_keeps_a_task_and_an_older_one_does_not() {
    let mut state = two_agents_on_two_computers();
    let lately = open_task(&mut state, "Said 2h ago");
    let long_ago = open_task(&mut state, "Said 30h ago");
    let edge = open_task(&mut state, "Said 24h ago");
    let now = at(DAY * 2);
    state.tasks.get_mut(&lately).unwrap().stated_at =
        Some(now - jiff::SignedDuration::from_hours(2));
    state.tasks.get_mut(&long_ago).unwrap().stated_at =
        Some(now - jiff::SignedDuration::from_hours(30));
    state.tasks.get_mut(&edge).unwrap().stated_at =
        Some(now - jiff::SignedDuration::from_hours(24));
    let events = [
        touched("agent_a", DAY * 2 - 30, lately),
        touched("agent_a", DAY * 2 - 40, long_ago),
        touched("agent_a", DAY * 2 - 50, edge),
    ];

    let sifted = sift(&state, lefts(&state, &events), now, |_| false);

    assert_eq!(kept_tasks(&sifted), vec![lately, edge]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn only_what_an_agent_touched_in_the_last_eight_hours_is_recent_without_git() {
    let mut state = two_agents_on_two_computers();
    let fresh = started(&mut state, "Fresh", 1, 0);
    let edge = started(&mut state, "Eight hours", 1, 0);
    let quiet = started(&mut state, "Nine hours", 1, 0);
    let now = at(30 * DAY);
    let events = [
        touched("agent_a", 30 * DAY - HOUR, fresh),
        touched("agent_a", 30 * DAY - 8 * HOUR, edge),
        touched("agent_a", 30 * DAY - 9 * HOUR, quiet),
    ];

    let sifted = sift(&state, lefts(&state, &events), now, |_| false);

    let recent: Vec<TaskId> = sifted.recent.iter().map(|one| one.task).collect();
    let older: Vec<TaskId> = sifted.older.iter().map(|one| one.task).collect();
    assert_eq!(
        recent,
        vec![fresh, edge],
        "eight hours exactly is still recent"
    );
    assert_eq!(older, vec![quiet]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn git_left_keeps_a_task_recent_for_a_week_and_older_after_it() {
    let mut state = two_agents_on_two_computers();
    let day = started(&mut state, "A day ago", 1, 0);
    let edge = started(&mut state, "Seven days", 1, 0);
    let stale = started(&mut state, "Eight days", 1, 0);
    let now = at(30 * DAY);
    let events = [
        touched("agent_a", 29 * DAY, day),
        touched("agent_a", 23 * DAY, edge),
        touched("agent_a", 22 * DAY, stale),
    ];

    let sifted = sift(&state, lefts(&state, &events), now, |_| true);

    let recent: Vec<TaskId> = sifted.recent.iter().map(|one| one.task).collect();
    let older: Vec<TaskId> = sifted.older.iter().map(|one| one.task).collect();
    assert_eq!(recent, vec![day, edge]);
    assert_eq!(older, vec![stale]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_the_person_passed_goes_apart_until_an_agent_writes_after_what_was_seen() {
    let mut state = two_agents_on_two_computers();
    let task = started(&mut state, "Passed", 1, 0);
    state.relay_passed.insert(task, at(50));
    let now = at(100);

    let before = lefts(&state, &[touched("agent_a", 40, task)]);
    assert!(passed(&state, &before[0]));
    let sifted = sift(&state, before, now, |_| true);
    assert!(sifted.recent.is_empty() && sifted.older.is_empty());
    assert_eq!(sifted.passed.len(), 1);

    let same_second = lefts(&state, &[touched("agent_a", 50, task)]);
    assert!(
        passed(&state, &same_second[0]),
        "a write at the pass is passed too"
    );

    let after = lefts(&state, &[touched("agent_a", 51, task)]);
    assert!(!passed(&state, &after[0]));
    let sifted = sift(&state, after, now, |_| false);
    assert_eq!(kept_tasks(&sifted), vec![task]);
    assert!(sifted.passed.is_empty());
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_passed_task_that_is_not_worth_picking_up_is_not_listed_as_passed() {
    let mut state = two_agents_on_two_computers();
    let bare = open_task(&mut state, "Bare");
    state.relay_passed.insert(bare, at(50));
    let events = [touched("agent_a", 40, bare)];

    let sifted = sift(&state, lefts(&state, &events), at(100 * DAY), |_| false);

    assert_eq!(sifted, Sifted::default());
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_parent_is_dropped_only_while_a_part_of_it_is_still_open() {
    let mut state = two_agents_on_two_computers();
    let parent = started(&mut state, "Parent", 2, 0);
    let part = started(&mut state, "Part", 1, 0);
    state.tasks.get_mut(&part).unwrap().part_of = Some(parent);
    let events = [touched("agent_a", 10, parent)];

    assert_eq!(
        sift(&state, lefts(&state, &events), at(30), |_| false),
        Sifted::default()
    );

    state.tasks.get_mut(&part).unwrap().status = crate::model::Status::Done;
    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);
    assert_eq!(kept_tasks(&sifted), vec![parent], "judged like any task");
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_left_task_that_no_longer_exists_is_dropped() {
    let mut state = two_agents_on_two_computers();
    let task = started(&mut state, "Gone soon", 1, 0);
    let left = lefts(&state, &[touched("agent_a", 10, task)]);
    state.tasks.remove(&task);

    assert_eq!(sift(&state, left, at(30), |_| true), Sifted::default());
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_busy_agent_leaves_only_the_few_tasks_worth_picking_up() {
    let mut state = two_agents_on_two_computers();
    let now = at(20 * DAY);
    let mut events = Vec::new();
    let mut worth = BTreeSet::new();
    for n in 0..60 {
        let task = open_task(&mut state, &format!("Bare {n}"));
        events.push(touched("agent_a", n * (20 * DAY / 60), task));
    }
    for n in 0..8 {
        let parent = started(&mut state, &format!("Parent {n}"), 3, 0);
        let part = started(&mut state, &format!("Part {n}"), 1, 0);
        state.tasks.get_mut(&part).unwrap().part_of = Some(parent);
        events.push(touched("agent_b", 20 * DAY - n * HOUR, parent));
        events.push(touched("agent_b", 20 * DAY - n * HOUR - 5, part));
        worth.insert(part);
    }
    for n in 0..4 {
        let task = started(&mut state, &format!("Started {n}"), 2, n as usize);
        events.push(touched("agent_a", 20 * DAY - n * 3 * DAY, task));
        worth.insert(task);
    }
    events.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));
    assert_eq!(lefts(&state, &events).len(), 60 + 16 + 4);

    let sifted = sift(&state, lefts(&state, &events), now, |_| false);

    assert_eq!(
        kept_tasks(&sifted).into_iter().collect::<BTreeSet<_>>(),
        worth
    );
    assert_eq!(sifted.recent.len() + sifted.older.len(), 12);
    assert!(
        sifted
            .recent
            .windows(2)
            .all(|pair| pair[0].at >= pair[1].at)
    );
}

#[test]
fn a_pass_by_the_person_keeps_the_latest_write_it_saw_whatever_order_they_arrive_in() {
    let mut state = State::default();
    let task = TaskId::generate();
    let pass = |who: &str, when: i64, seen: i64| {
        Event::new(
            id(who),
            at(when),
            Op::RelayPass {
                task,
                seen: at(seen),
            },
        )
    };

    state.apply(&pass("dev_person", 100, 10));
    assert_eq!(state.relay_passed.get(&task), Some(&at(10)));

    state.apply(&pass("dev_person", 101, 30));
    state.apply(&pass("dev_other", 99, 20));
    assert_eq!(
        state.relay_passed.get(&task),
        Some(&at(30)),
        "the later write seen wins, not the later clock of the pass"
    );
}

#[test]
fn a_pass_from_an_assistant_device_is_ignored() {
    let mut state = two_agents_on_two_computers();
    let task = TaskId::generate();

    state.apply(&Event::new(
        id("agent_a"),
        at(10),
        Op::RelayPass { task, seen: at(5) },
    ));

    assert!(state.relay_passed.is_empty());
}

#[cfg(tisty_flag = "relay")]
fn finished(state: &mut State, title: &str, done: usize, said: usize) -> TaskId {
    let task = open_task(state, title);
    let one = state.tasks.get_mut(&task).unwrap();
    one.volume.steps = done + said;
    one.volume.steps_done = done;
    one.volume.steps_said = said;
    task
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_with_every_step_finished_is_dropped_unless_git_is_pending() {
    let mut state = two_agents_on_two_computers();
    let ticked = finished(&mut state, "All ticked", 3, 0);
    let mixed = finished(&mut state, "Ticked and said", 1, 2);
    let events = [
        touched("agent_a", 20, mixed),
        touched("agent_a", 10, ticked),
    ];

    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);
    assert_eq!(sifted, Sifted::default());

    let sifted = sift(&state, lefts(&state, &events), at(30), |one| {
        one.task == ticked
    });
    assert_eq!(kept_tasks(&sifted), vec![ticked]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_state_said_an_hour_ago_does_not_keep_a_task_whose_steps_are_all_finished() {
    let mut state = two_agents_on_two_computers();
    let task = finished(&mut state, "All done", 2, 0);
    let now = at(DAY);
    state.tasks.get_mut(&task).unwrap().stated_at = Some(now - jiff::SignedDuration::from_hours(1));
    let events = [touched("agent_a", DAY - 60, task)];

    let sifted = sift(&state, lefts(&state, &events), now, |_| false);

    assert_eq!(sifted, Sifted::default());
}

#[cfg(tisty_flag = "relay")]
#[test]
fn a_task_with_steps_left_is_kept_while_the_finished_ones_are_not_all() {
    let mut state = two_agents_on_two_computers();
    let task = finished(&mut state, "Almost", 2, 0);
    state.tasks.get_mut(&task).unwrap().volume.steps = 3;
    let events = [touched("agent_a", 10, task)];

    let sifted = sift(&state, lefts(&state, &events), at(30), |_| false);

    assert_eq!(kept_tasks(&sifted), vec![task]);
}

#[cfg(tisty_flag = "relay")]
#[test]
fn showing_a_task_again_forgets_the_pass_unless_an_assistant_asks() {
    let mut state = two_agents_on_two_computers();
    let task = TaskId::generate();
    state.apply(&Event::new(
        id("dev_person"),
        at(10),
        Op::RelayPass { task, seen: at(5) },
    ));

    state.apply(&Event::new(id("agent_a"), at(20), Op::RelayShow { task }));
    assert!(
        state.relay_passed.contains_key(&task),
        "an agent cannot bring it back"
    );

    state.apply(&Event::new(
        id("dev_person"),
        at(30),
        Op::RelayShow { task },
    ));
    assert!(state.relay_passed.is_empty());

    state.apply(&Event::new(
        id("dev_person"),
        at(40),
        Op::RelayShow { task },
    ));
    assert!(
        state.relay_passed.is_empty(),
        "showing what was not passed changes nothing"
    );
}
