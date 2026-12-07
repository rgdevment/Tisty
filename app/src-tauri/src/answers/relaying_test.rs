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

/// A moment after every event these tests write, so what they leave is recent.
fn now() -> jiff::Timestamp {
    at(100)
}

const HOUR: i64 = 3_600;
const DAY: i64 = 86_400;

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
            dropped: None,
            paged: false,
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
        let mut one = Task::new(task, title, "a1");
        // Said lately, so a task with nothing ticked still counts as half done.
        one.stated_at = Some(at(90));
        self.state.tasks.insert(task, one);
        task
    }

    /// A task with `done` steps ticked and `all` in all.
    fn add_started(&mut self, title: &str, done: usize, all: usize) -> TaskId {
        let task = TaskId::generate();
        let mut one = Task::new(task, title, "a1");
        one.volume.steps = all;
        one.volume.steps_done = done;
        self.state.tasks.insert(task, one);
        task
    }
}

#[test]
fn a_row_maps_the_task_its_list_the_client_the_steps_and_the_next_one() {
    let world = world();
    let events = [touched("agent_far", 40, world.task, Some("claude-code"))];

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

    let places: Vec<&Place> = all.iter().map(|one| &one.place).collect();
    assert_eq!(
        places,
        vec![
            &Place::Here,
            &Place::Unknown,
            &Place::Named {
                name: "Studio".into()
            }
        ],
        "this computer first, then newest first"
    );
    assert_eq!(all[1].client, None);
}

#[test]
fn a_list_less_task_has_no_list_and_no_steps_has_no_next() {
    let mut world = world();
    let bare = world.add_task("Bare");
    let events = [touched("agent_far", 5, bare, None)];

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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

    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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
    assert!(!rows(&world.state, world.here(), &events, &[], now()).rows[0].stale);

    let task = world.state.tasks.get_mut(&world.task).unwrap();
    task.stated_at = Some(at(10));
    assert!(rows(&world.state, world.here(), &events, &[], now()).rows[0].stale);

    let task = world.state.tasks.get_mut(&world.task).unwrap();
    task.steps_moved_at = Some(at(5));
    assert!(!rows(&world.state, world.here(), &events, &[], now()).rows[0].stale);
}

#[test]
fn nothing_an_agent_wrote_means_no_rows() {
    let world = world();
    let events = [touched("pc_here", 5, world.task, None)];

    assert!(
        rows(&world.state, world.here(), &events, &[], now())
            .rows
            .is_empty()
    );
    assert!(
        rows(&world.state, world.here(), &[], &[], now())
            .rows
            .is_empty()
    );
}

#[test]
fn the_wire_form_of_a_row_is_camel_case_with_a_tagged_place() {
    let world = world();
    let events = [touched("agent_far", 40, world.task, Some("codex"))];
    let all = rows(&world.state, world.here(), &events, &[], now()).rows;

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

    assert_eq!(
        rows(&world.state, world.here(), &events, &[], now())
            .rows
            .len(),
        6
    );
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

    let all = rows(&world.state, world.here(), &events, &records, now()).rows;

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
        rows(&world.state, world.here(), &events, &wrong_task, now()).rows[0]
            .git
            .is_none()
    );

    let wrong_computer = [recent(Some(world.task), Computer::Here)];
    assert!(
        rows(&world.state, world.here(), &events, &wrong_computer, now()).rows[0]
            .git
            .is_none()
    );

    let no_task = [recent(None, Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &no_task, now()).rows[0]
            .git
            .is_none()
    );

    let joined = [recent(Some(world.task), Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &joined, now()).rows[0]
            .git
            .is_some()
    );
    assert!(
        rows(&world.state, world.here(), &events, &[], now()).rows[0]
            .git
            .is_none()
    );
}

fn no_git(task: TaskId, computer: Computer) -> Recent {
    let mut one = recent(Some(task), computer);
    one.uncommitted = 0;
    one.ahead = 0;
    one
}

#[test]
fn git_is_pending_for_uncommitted_changes_or_commits_not_safe_on_the_remote() {
    let mut one = no_git(TaskId::generate(), Computer::Here);
    assert!(!pending(&one));

    one.uncommitted = 1;
    assert!(pending(&one));

    one.uncommitted = 0;
    one.ahead = 3;
    for upstream in [Upstream::Set, Upstream::None] {
        one.upstream = upstream;
        assert!(
            pending(&one),
            "commits ahead count with an upstream or none"
        );
    }
    one.upstream = Upstream::Gone;
    assert!(
        !pending(&one),
        "commits behind a gone upstream were pushed and merged, maybe squashed"
    );
    one.uncommitted = 1;
    assert!(
        pending(&one),
        "uncommitted changes count with a gone upstream"
    );
    one.uncommitted = 0;

    one.ahead = 0;
    for upstream in [Upstream::Set, Upstream::None, Upstream::Gone] {
        one.upstream = upstream;
        assert!(!pending(&one), "nothing ahead says nothing");
    }
}

#[test]
fn a_task_is_pending_when_any_of_its_records_on_that_computer_is() {
    let mut world = world();
    let bare = world.add_started("Two folders", 0, 2);
    let events = [touched("agent_far", 40, bare, None)];
    let studio = || Computer::Named("Studio".into());
    let records = [no_git(bare, studio()), recent(Some(bare), studio())];

    let all = rows(&world.state, world.here(), &events, &records, now()).rows;

    assert_eq!(all.len(), 1, "the second record keeps it");
    assert!(all[0].pending);
}

#[test]
fn a_row_says_whether_git_has_something_left() {
    let mut world = world();
    let other = world.add_task("Other");
    let events = [
        touched("agent_far", 40, world.task, None),
        touched("agent_far", 30, other, None),
    ];
    let records = [recent(Some(world.task), Computer::Named("Studio".into()))];

    let all = rows(&world.state, world.here(), &events, &records, now()).rows;

    assert!(all[0].pending);
    assert!(!all[1].pending, "no record, nothing pending");

    let clean = [no_git(world.task, Computer::Named("Studio".into()))];
    let all = rows(&world.state, world.here(), &events, &clean, now()).rows;
    assert!(!all[0].pending);
    assert!(all[0].git.is_some());
}

#[test]
fn this_computer_s_rows_and_those_with_git_pending_come_before_the_rest_newest_first() {
    let mut world = world();
    let far_new = world.add_task("Far new");
    let far_pending = world.add_task("Far pending");
    let far_old = world.add_task("Far old");
    let here_old = world.add_task("Here old");
    let events = [
        touched("agent_far", 60, far_new, None),
        touched("agent_far", 50, far_pending, None),
        touched("agent_far", 40, far_old, None),
        touched("agent_here", 30, here_old, None),
        touched("agent_far", 20, world.task, None),
    ];
    let records = [recent(Some(far_pending), Computer::Named("Studio".into()))];

    let all = rows(&world.state, world.here(), &events, &records, now()).rows;

    let titles: Vec<&str> = all.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(
        titles,
        vec![
            "Far pending",
            "Here old",
            "Far new",
            "Far old",
            "Ship the relay"
        ]
    );
}

#[test]
fn a_task_with_nothing_done_stays_for_its_git_and_goes_without_it() {
    let mut world = world();
    let bare = world.add_started("Nothing ticked", 0, 3);
    let events = [touched("agent_far", 40, bare, None)];

    assert!(
        rows(&world.state, world.here(), &events, &[], now())
            .rows
            .is_empty()
    );

    let pushed = [no_git(bare, Computer::Named("Studio".into()))];
    assert!(
        rows(&world.state, world.here(), &events, &pushed, now())
            .rows
            .is_empty()
    );

    let kept = [recent(Some(bare), Computer::Named("Studio".into()))];
    let all = rows(&world.state, world.here(), &events, &kept, now()).rows;
    assert_eq!(all.len(), 1);
    assert!(all[0].pending);
}

#[test]
fn what_an_agent_left_quiet_for_over_eight_hours_is_old_and_counted_apart() {
    let mut world = world();
    let quiet = world.add_started("Nine hours", 1, 2);
    let fresh = world.add_started("Fresh", 1, 2);
    let edge = world.add_started("Eight hours", 1, 2);
    let events = [
        touched("agent_far", 100, fresh, None),
        touched("agent_far", 100 - 8 * HOUR, edge, None),
        touched("agent_far", 100 - 9 * HOUR, quiet, None),
    ];

    let card = rows(&world.state, world.here(), &events, &[], now());

    let seen: Vec<(&str, bool)> = card
        .rows
        .iter()
        .map(|one| (one.title.as_str(), one.old))
        .collect();
    assert_eq!(
        seen,
        vec![
            ("Fresh", false),
            ("Eight hours", false),
            ("Nine hours", true)
        ]
    );
    assert_eq!(card.older, 1);
}

#[test]
fn with_git_pending_a_row_stays_recent_for_a_week() {
    let mut world = world();
    let kept = world.add_started("Pending", 1, 2);
    let stale = world.add_started("Pending long ago", 1, 2);
    let events = [
        touched("agent_far", 100 - 6 * DAY, kept, None),
        touched("agent_far", 100 - 8 * DAY, stale, None),
    ];
    let studio = || Computer::Named("Studio".into());
    let records = [recent(Some(kept), studio()), recent(Some(stale), studio())];

    let card = rows(&world.state, world.here(), &events, &records, now());

    let seen: Vec<(&str, bool)> = card
        .rows
        .iter()
        .map(|one| (one.title.as_str(), one.old))
        .collect();
    assert_eq!(seen, vec![("Pending", false), ("Pending long ago", true)]);
    assert_eq!(card.older, 1);
}

#[test]
fn a_gone_upstream_with_commits_ahead_is_not_kept_recent_but_with_uncommitted_files_it_is() {
    let mut world = world();
    let merged = world.add_started("Merged away", 1, 2);
    let dirty = world.add_started("Dirty too", 1, 2);
    let events = [
        touched("agent_far", 100 - 2 * DAY, merged, None),
        touched("agent_far", 100 - 2 * DAY, dirty, None),
    ];
    let studio = || Computer::Named("Studio".into());
    let mut gone = recent(Some(merged), studio());
    gone.upstream = Upstream::Gone;
    gone.ahead = 3;
    gone.uncommitted = 0;
    let mut left = recent(Some(dirty), studio());
    left.upstream = Upstream::Gone;
    left.ahead = 3;
    left.uncommitted = 1;

    let card = rows(&world.state, world.here(), &events, &[gone, left], now());

    let seen: Vec<(&str, bool)> = card
        .rows
        .iter()
        .map(|one| (one.title.as_str(), one.old))
        .collect();
    assert_eq!(seen, vec![("Dirty too", false), ("Merged away", true)]);
    assert_eq!(card.older, 1);
}

#[test]
fn old_rows_come_after_the_recent_ones_even_when_they_are_here_or_pending() {
    let mut world = world();
    let old_here = world.add_started("Old here", 1, 2);
    let old_pending = world.add_started("Old pending", 1, 2);
    let recent_far = world.add_started("Recent far", 1, 2);
    let events = [
        touched("agent_far", 10, recent_far, None),
        touched("agent_here", 10 - 9 * DAY, old_here, None),
        touched("agent_far", 10 - 10 * DAY, old_pending, None),
    ];
    let records = [recent(Some(old_pending), Computer::Named("Studio".into()))];

    let card = rows(&world.state, world.here(), &events, &records, now());

    let titles: Vec<&str> = card.rows.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, vec!["Recent far", "Old here", "Old pending"]);
    assert_eq!(card.older, 2);
    assert_eq!(card.rows.iter().filter(|one| one.old).count(), 2);
}

#[test]
fn a_task_the_person_passed_goes_last_marked_passed_until_an_agent_writes_again() {
    let mut world = world();
    let other = world.add_started("Other", 1, 2);
    world.state.relay_passed.insert(world.task, at(50));
    let before = [
        touched("agent_far", 40, world.task, None),
        touched("agent_far", 30, other, None),
    ];

    let card = rows(&world.state, world.here(), &before, &[], now());

    let seen: Vec<(&str, bool, bool)> = card
        .rows
        .iter()
        .map(|one| (one.title.as_str(), one.passed, one.old))
        .collect();
    assert_eq!(
        seen,
        vec![("Other", false, false), ("Ship the relay", true, true)]
    );
    assert_eq!(card.older, 1, "passed rows wait behind Show older");

    let after = [touched("agent_far", 70, world.task, None)];
    let card = rows(&world.state, world.here(), &after, &[], now());
    assert_eq!(card.rows.len(), 1);
    assert!(!card.rows[0].passed);
    assert_eq!(card.older, 0);
}

#[test]
fn passed_rows_come_after_the_older_ones() {
    let mut world = world();
    let old = world.add_started("Old", 1, 2);
    world.state.relay_passed.insert(world.task, at(50));
    let events = [
        touched("agent_far", 40, world.task, None),
        touched("agent_far", 100 - 9 * HOUR, old, None),
    ];

    let card = rows(&world.state, world.here(), &events, &[], now());

    let titles: Vec<&str> = card.rows.iter().map(|one| one.title.as_str()).collect();
    assert_eq!(titles, vec!["Old", "Ship the relay"]);
    assert_eq!(card.older, 2);
}

#[test]
fn the_wire_form_of_the_card_and_its_rows_says_pending_old_and_older() {
    let world = world();
    let events = [touched("agent_far", 40, world.task, None)];
    let card = rows(&world.state, world.here(), &events, &[], now());

    let wire = serde_json::to_value(&card).unwrap();

    assert_eq!(wire["older"], 0);
    assert_eq!(wire["rows"][0]["pending"], false);
    assert_eq!(wire["rows"][0]["old"], false);
    assert_eq!(wire["rows"][0]["passed"], false);
}

#[test]
fn a_busy_agent_leaves_only_the_few_tasks_worth_picking_up() {
    let mut world = world();
    let mut events = Vec::new();
    // 60 bare tasks over 20 days: nothing ticked, no git, said long ago.
    for n in 0..60 {
        let task = world.add_started(&format!("Bare {n}"), 0, 4);
        world.state.tasks.get_mut(&task).unwrap().stated_at = Some(at(-30 * DAY));
        events.push(touched("agent_far", 100 - (n % 20) * DAY, task, None));
    }
    // 10 parents holding a part each: the parent is dropped, its part kept.
    let mut parts = Vec::new();
    for n in 0..10 {
        let parent = world.add_started(&format!("Parent {n}"), 0, 0);
        let part = world.add_started(&format!("Part {n}"), 1, 3);
        world.state.tasks.get_mut(&part).unwrap().part_of = Some(parent);
        events.push(touched("agent_far", 90 - n, parent, None));
        events.push(touched("agent_far", 80 - n, part, None));
        parts.push(part);
    }
    // 5 with steps done: 3 touched in the last hours, 2 days ago.
    for n in 0..5 {
        let task = world.add_started(&format!("Started {n}"), 2, 5);
        let ago = if n < 3 { n * HOUR } else { (2 + n) * DAY };
        events.push(touched("agent_far", 100 - ago, task, None));
    }
    // 4 with every step ticked and a state said lately: nothing left to pick up.
    for n in 0..4 {
        let task = world.add_started(&format!("Finished {n}"), 3, 3);
        world.state.tasks.get_mut(&task).unwrap().stated_at = Some(at(90));
        events.push(touched("agent_far", 100 - n, task, None));
    }
    // 5 bare ones with a commit not pushed.
    let mut records = Vec::new();
    for n in 0..5 {
        let task = world.add_started(&format!("Unpushed {n}"), 0, 2);
        world.state.tasks.get_mut(&task).unwrap().stated_at = Some(at(-30 * DAY));
        events.push(touched("agent_far", 100 - n, task, None));
        records.push(recent(Some(task), Computer::Named("Studio".into())));
    }
    events.sort_by(|a, b| b.sort_key().cmp(&a.sort_key()));

    let card = rows(&world.state, world.here(), &events, &records, now());

    // 80 tasks touched; 10 parts + 3 started recent + 5 unpushed, 2 older behind the button.
    assert_eq!(card.rows.len(), 20);
    assert_eq!(card.rows.iter().filter(|one| !one.old).count(), 18);
    assert_eq!(card.older, 2);
    assert!(card.rows.iter().all(|one| !one.title.starts_with("Bare")));
    assert!(card.rows.iter().all(|one| !one.title.starts_with("Parent")));
}
