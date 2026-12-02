use super::*;
use tisty_core::Named;
use tisty_core::Op;
use tisty_core::event::TaskPatch;
use tisty_core::model::{List, Step, Task};

fn id(name: &str) -> DeviceId {
    DeviceId(name.into())
}

fn at(second: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_second(1_760_000_000 + second).unwrap()
}

fn touched(who: &str, second: i64, task: TaskId, via: Option<&str>) -> Event {
    let mut event = Event::new(
        id(who),
        at(second),
        Op::TaskUpdate {
            id: task,
            d: TaskPatch::default(),
        },
    );
    event.via = via.map(str::to_string);
    event
}

struct World {
    state: State,
    task: TaskId,
    agent: DeviceId,
    machine: DeviceId,
}

fn world() -> World {
    let mut state = State::default();
    for agent in ["agent_here", "agent_far", "agent_lost"] {
        state.assistants.insert(id(agent));
    }
    state.hosts.insert(id("agent_here"), id("pc_here"));
    state.hosts.insert(id("agent_far"), id("pc_far"));
    state.named.insert(
        id("pc_far"),
        Named {
            name: "Studio".into(),
            os: None,
        },
    );
    let list = ulid::Ulid::generate();
    state.lists.insert(list, List::new(list, "Launch", "a0"));
    let task = TaskId::generate();
    let mut one = Task::new(task, "Ship the relay", "a0");
    one.list = Some(list);
    one.steps = ["done one", "next up", "later"]
        .iter()
        .enumerate()
        .map(|(n, text)| Step {
            id: ulid::Ulid::generate(),
            text: (*text).into(),
            done: n == 0,
            order: format!("a{n}"),
            by_agent: false,
            said: false,
        })
        .collect();
    one.volume.steps = 3;
    one.volume.steps_done = 1;
    state.tasks.insert(task, one);
    World {
        state,
        task,
        agent: id("agent_here"),
        machine: id("pc_here"),
    }
}

impl World {
    fn here(&self) -> Here<'_> {
        Here {
            agent: Some(&self.agent),
            machine: Some(&self.machine),
        }
    }

    fn add_task(&mut self, title: &str) -> TaskId {
        let task = TaskId::generate();
        self.state.tasks.insert(task, Task::new(task, title, "a1"));
        task
    }
}

#[test]
fn a_row_maps_the_task_its_list_the_client_the_steps_and_the_next_one() {
    let world = world();
    let events = [touched("agent_far", 40, world.task, Some("claude-code"))];

    let all = rows(&world.state, world.here(), &events, &[]);

    assert_eq!(all.len(), 1, "{all:?}");
    let row = &all[0];
    assert_eq!(row.task, world.task.to_string());
    assert_eq!(row.title, "Ship the relay");
    assert_eq!(row.list.as_deref(), Some("Launch"));
    assert_eq!(row.at, at(40).to_string());
    assert_eq!(row.client.as_deref(), Some("Claude Code"));
    assert_eq!(
        row.place,
        Place::Named {
            name: "Studio".into()
        }
    );
    assert_eq!((row.done, row.all), (1, 3));
    assert_eq!(row.next.as_deref(), Some("next up"));
    assert!(!row.stale);
}

#[test]
fn the_place_is_here_named_or_unknown() {
    let mut world = world();
    let far = world.task;
    let here = world.add_task("Here");
    let lost = world.add_task("Lost");
    let events = [
        touched("agent_lost", 30, lost, None),
        touched("agent_here", 20, here, None),
        touched("agent_far", 10, far, None),
    ];

    let all = rows(&world.state, world.here(), &events, &[]);

    let places: Vec<&Place> = all.iter().map(|one| &one.place).collect();
    assert_eq!(
        places,
        vec![
            &Place::Unknown,
            &Place::Here,
            &Place::Named {
                name: "Studio".into()
            }
        ]
    );
    assert_eq!(all[0].client, None);
}

#[test]
fn a_list_less_task_has_no_list_and_no_steps_has_no_next() {
    let mut world = world();
    let bare = world.add_task("Bare");
    let events = [touched("agent_far", 5, bare, None)];

    let all = rows(&world.state, world.here(), &events, &[]);

    assert_eq!(all[0].list, None);
    assert_eq!((all[0].done, all[0].all), (0, 0));
    assert_eq!(all[0].next, None);
}

#[test]
fn every_task_left_is_a_row_newest_first() {
    let mut world = world();
    let tasks: Vec<TaskId> = (0..5).map(|n| world.add_task(&format!("T{n}"))).collect();
    let events: Vec<Event> = tasks
        .iter()
        .enumerate()
        .rev()
        .map(|(n, task)| touched("agent_far", n as i64, *task, None))
        .collect();

    let all = rows(&world.state, world.here(), &events, &[]);

    let titles: Vec<&str> = all.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, vec!["T4", "T3", "T2", "T1", "T0"]);
}

#[test]
fn a_task_touched_twice_is_one_row_at_its_newest_touch() {
    let mut world = world();
    let other = world.add_task("Other");
    let events = [
        touched("agent_far", 30, world.task, None),
        touched("agent_far", 20, other, None),
        touched("agent_far", 10, world.task, None),
    ];

    let all = rows(&world.state, world.here(), &events, &[]);

    let titles: Vec<&str> = all.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, vec!["Ship the relay", "Other"]);
    assert_eq!(all[0].at, at(30).to_string());
}

#[test]
fn two_agents_at_the_same_second_come_in_device_order_once_sorted_newest_first() {
    let mut world = world();
    let by_far = world.add_task("By far");
    let by_here = world.add_task("By here");
    let mut events = vec![
        touched("agent_here", 50, by_here, None),
        touched("agent_far", 50, by_far, None),
    ];
    events.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));

    let all = rows(&world.state, world.here(), &events, &[]);

    let titles: Vec<&str> = all.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, vec!["By here", "By far"]);
}

#[test]
fn a_row_is_stale_only_when_a_state_was_written_and_the_steps_moved_after_it() {
    let mut world = world();
    let events = [touched("agent_far", 5, world.task, None)];

    world
        .state
        .tasks
        .get_mut(&world.task)
        .unwrap()
        .steps_moved_at = Some(at(50));
    assert!(!rows(&world.state, world.here(), &events, &[])[0].stale);

    let task = world.state.tasks.get_mut(&world.task).unwrap();
    task.stated_at = Some(at(10));
    assert!(rows(&world.state, world.here(), &events, &[])[0].stale);

    let task = world.state.tasks.get_mut(&world.task).unwrap();
    task.steps_moved_at = Some(at(5));
    assert!(!rows(&world.state, world.here(), &events, &[])[0].stale);
}

#[test]
fn nothing_an_agent_wrote_means_no_rows() {
    let world = world();
    let events = [touched("pc_here", 5, world.task, None)];

    assert!(rows(&world.state, world.here(), &events, &[]).is_empty());
    assert!(rows(&world.state, world.here(), &[], &[]).is_empty());
}

#[test]
fn the_wire_form_of_a_row_is_camel_case_with_a_tagged_place() {
    let world = world();
    let events = [touched("agent_far", 40, world.task, Some("codex"))];
    let all = rows(&world.state, world.here(), &events, &[]);

    let wire = serde_json::to_value(&all[0]).unwrap();

    assert_eq!(wire["place"]["kind"], "named");
    assert_eq!(wire["place"]["name"], "Studio");
    assert_eq!(wire["client"], "Codex");
    assert!(wire.get("stale").is_some());
    assert_eq!(
        serde_json::to_value(Place::Here).unwrap(),
        serde_json::json!({ "kind": "here" })
    );
    assert_eq!(
        serde_json::to_value(Place::Unknown).unwrap(),
        serde_json::json!({ "kind": "unknown" })
    );
}

#[test]
fn handing_a_task_gives_its_block_and_only_for_a_task_that_was_left() {
    let mut world = world();
    let quiet = world.add_task("Nobody touched this");
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));
    let events = [touched("agent_far", 40, world.task, Some("claude-code"))];

    let block = handed(&paths, &world.state, world.here(), &events, world.task).unwrap();

    assert!(block.contains("Task: \"Ship the relay\" in Launch, 1 of 3 steps ticked."));
    assert!(block.contains("by Claude Code on Studio."));
    assert!(block.contains("- next up"));
    assert!(block.contains("Git: not known to Tisty."));
    assert_eq!(
        handed(&paths, &world.state, world.here(), &events, quiet),
        None
    );
    assert_eq!(
        handed(
            &paths,
            &world.state,
            world.here(),
            &events,
            TaskId::generate()
        ),
        None
    );
}

#[test]
fn handing_a_task_works_for_the_oldest_row_too() {
    let mut world = world();
    let old = world.add_task("Old one");
    let newer: Vec<Event> = (0..5)
        .map(|n| {
            let task = world.add_task(&format!("N{n}"));
            touched("agent_far", 100 + n, task, None)
        })
        .collect();
    let mut events: Vec<Event> = newer.into_iter().rev().collect();
    events.push(touched("agent_far", 1, old, None));
    let room = tempfile::tempdir().unwrap();
    let paths = Paths::new(room.path().join("data"), room.path().join("config"));

    assert_eq!(rows(&world.state, world.here(), &events, &[]).len(), 6);
    let block = handed(&paths, &world.state, world.here(), &events, old).unwrap();

    assert!(block.contains("Task: \"Old one\""), "{block}");
}

#[test]
fn the_ids_hand_over_the_agent_and_the_machine_of_this_install() {
    let ids = Ids {
        agent: Some(id("agent_here")),
        machine: id("pc_here"),
    };
    let none = Ids {
        agent: None,
        machine: id("pc_here"),
    };

    assert_eq!(ids.here().agent, Some(&id("agent_here")));
    assert_eq!(ids.here().machine, Some(&id("pc_here")));
    assert_eq!(none.here().agent, None);
}

fn recent(task: Option<TaskId>, computer: Computer) -> Recent {
    Recent {
        computer,
        repo: None,
        client: None,
        task,
        branch: Some("feat/x".into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 2,
        ahead: 1,
        behind: 0,
        upstream: Upstream::Set,
        checked: at(30),
        last: at(35),
        open_turn: false,
        folder: Some("/work".into()),
        repo_name: None,
        travels: true,
    }
}

#[test]
fn git_carries_the_record_and_cut_only_for_an_open_turn() {
    let closed = git(&recent(None, Computer::Here));
    assert_eq!(closed.branch.as_deref(), Some("feat/x"));
    assert_eq!((closed.uncommitted, closed.ahead), (2, 1));
    assert_eq!(closed.upstream, Upstream::Set);
    assert_eq!(closed.checked, at(30).to_string());
    assert_eq!(closed.cut, None);

    let mut open = recent(None, Computer::Here);
    open.open_turn = true;
    assert_eq!(git(&open).cut, Some(at(35).to_string()));
}

#[test]
fn the_wire_form_of_git_is_camel_case_without_commands() {
    let wire = serde_json::to_value(git(&recent(None, Computer::Here))).unwrap();
    assert_eq!(wire["upstream"], "set");
    assert_eq!(wire["checked"], at(30).to_string());
    assert!(wire["cut"].is_null());
    assert!(wire.get("commands").is_none());
    assert!(wire.get("main").is_none());
}

#[test]
fn a_row_joins_the_record_of_its_task_on_its_own_computer() {
    let world = world();
    let events = [touched("agent_here", 40, world.task, None)];
    let records = [
        recent(Some(world.task), Computer::Named("Studio".into())),
        recent(Some(world.task), Computer::Here),
    ];

    let all = rows(&world.state, world.here(), &events, &records);

    assert_eq!(
        all[0].git.as_ref().unwrap().branch.as_deref(),
        Some("feat/x")
    );
    let wire = serde_json::to_value(&all[0]).unwrap();
    assert_eq!(wire["git"]["ahead"], 1);
}

#[test]
fn a_record_of_another_task_or_another_computer_gives_no_git() {
    let mut world = world();
    let other = world.add_task("Other");
    let events = [touched("agent_far", 40, world.task, None)];

    let wrong_task = [recent(Some(other), Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &wrong_task)[0]
            .git
            .is_none()
    );

    let wrong_computer = [recent(Some(world.task), Computer::Here)];
    assert!(
        rows(&world.state, world.here(), &events, &wrong_computer)[0]
            .git
            .is_none()
    );

    let no_task = [recent(None, Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &no_task)[0]
            .git
            .is_none()
    );

    let joined = [recent(Some(world.task), Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &joined)[0]
            .git
            .is_some()
    );
    assert!(
        rows(&world.state, world.here(), &events, &[])[0]
            .git
            .is_none()
    );
}
