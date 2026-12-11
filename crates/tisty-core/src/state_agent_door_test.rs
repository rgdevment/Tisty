use super::*;
use crate::door::AGENTS_WIDER_FROM;
use crate::event::{DeviceId, DeviceKind, Event, Handing, Resolve, StepAdd, StepRef, TaskPatch};
use crate::model::{Owner, Priority};
use ulid::Ulid;

const AGENT: &str = "dev_agent";
const OTHER: &str = "dev_other";
const PERSON: &str = "mac0";

/// Past the door; `before` is a day short of it, past the older one.
fn after(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(AGENTS_WIDER_FROM.as_millisecond() + ms).unwrap()
}

fn before(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(AGENTS_WIDER_FROM.as_millisecond() - 86_400_000 + ms).unwrap()
}

fn ev(ms: i64, who: &str, op: Op) -> Event {
    Event::new(DeviceId(who.into()), after(ms), op)
}

fn old(ms: i64, who: &str, op: Op) -> Event {
    Event::new(DeviceId(who.into()), before(ms), op)
}

fn joined(who: &str) -> Event {
    ev(
        1,
        who,
        Op::DeviceJoin {
            d: DeviceId(who.into()),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    )
}

fn add(ms: i64, who: &str, id: TaskId, for_person: bool) -> Event {
    let mut d = crate::event::TaskAdd::new("write the notes", "a0");
    d.for_person = for_person;
    ev(ms, who, Op::TaskAdd { id, d })
}

fn word(ms: i64, who: &str, id: TaskId) -> Event {
    ev(
        ms,
        who,
        Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()).as_word(true),
        },
    )
}

/// The log applied one by one and replayed fresh must land on the same tasks.
fn play(log: &[Event]) -> State {
    let mut live = State::default();
    for one in log {
        live.apply(one);
    }
    let replayed = State::replay(log);
    assert_eq!(
        live.tasks, replayed.tasks,
        "replay differs from the live apply"
    );
    replayed
}

fn log_of(extra: Vec<Event>) -> Vec<Event> {
    let mut log = vec![joined(AGENT), joined(OTHER)];
    log.extend(extra);
    log
}

fn plan(title: &str) -> TaskPatch {
    TaskPatch {
        title: Some(title.into()),
        priority: Some(Priority::Do),
        tags: Some(Vec::new()),
        ..Default::default()
    }
}

fn update(ms: i64, who: &str, id: TaskId, d: TaskPatch) -> Event {
    ev(ms, who, Op::TaskUpdate { id, d })
}

// --- TaskUpdate ---

#[test]
fn an_agent_plans_the_persons_open_task_after_the_door() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        update(3, AGENT, id, plan("write the notes now")),
    ]));

    let task = &state.tasks[&id];
    assert_eq!(task.title, "write the notes now");
    assert_eq!(task.priority, Priority::Do);
}

#[test]
fn an_agent_plan_on_the_persons_task_is_dropped_before_the_door() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        old(
            2,
            PERSON,
            Op::TaskAdd {
                id,
                d: crate::event::TaskAdd::new("write the notes", "a0"),
            },
        ),
        old(
            3,
            AGENT,
            Op::TaskUpdate {
                id,
                d: TaskPatch {
                    priority: Some(Priority::Do),
                    ..Default::default()
                },
            },
        ),
    ]));

    assert_ne!(state.tasks[&id].priority, Priority::Do);
}

#[test]
fn an_agent_cannot_repeat_convert_or_open_the_persons_task() {
    let id = Ulid::generate();
    let patches = [
        TaskPatch {
            repeat: Some(Some(daily())),
            ..Default::default()
        },
        TaskPatch {
            read_as: Some(Some(crate::model::Reading::Routine)),
            ..Default::default()
        },
        TaskPatch {
            open_to_agents: Some(true),
            ..Default::default()
        },
        // A plan mixed with a refused field is refused whole.
        TaskPatch {
            priority: Some(Priority::Do),
            open_to_agents: Some(true),
            ..Default::default()
        },
    ];
    for d in patches {
        let state = play(&log_of(vec![
            add(2, PERSON, id, false),
            update(3, AGENT, id, d),
        ]));
        let task = &state.tasks[&id];
        assert!(task.repeat.is_none());
        assert!(task.read_as.is_none());
        assert!(!task.open_to_agents);
        assert_ne!(task.priority, Priority::Do);
    }
}

#[test]
fn an_agent_plan_on_a_closed_task_of_the_person_is_dropped() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ev(3, PERSON, Op::TaskDone { id, filled: false }),
        update(4, AGENT, id, plan("late")),
    ]));

    assert_eq!(state.tasks[&id].title, "write the notes");
}

// --- TaskUnresolve ---

#[test]
fn an_agent_takes_back_its_own_word_only() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        word(3, AGENT, id),
        ev(4, AGENT, Op::TaskUnresolve { id }),
    ]));
    assert!(state.tasks[&id].resolved.is_none());

    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        word(3, OTHER, id),
        ev(4, AGENT, Op::TaskUnresolve { id }),
    ]));
    assert!(
        state.tasks[&id].resolved.is_some(),
        "another device's word stays"
    );

    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        word(3, AGENT, id),
        ev(4, PERSON, Op::TaskDone { id, filled: false }),
        ev(5, AGENT, Op::TaskUnresolve { id }),
    ]));
    assert!(
        state.tasks[&id].resolved.is_some(),
        "a closed task keeps its mark"
    );
}

#[test]
fn an_agent_cannot_take_back_its_word_before_the_door() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        word(3, AGENT, id),
        old(4, AGENT, Op::TaskUnresolve { id }),
    ]));
    // The old event is earlier than the word in the log but judged by its own stamp.
    assert!(state.tasks[&id].resolved.is_some());
}

// --- TaskDrop ---

#[test]
fn an_agent_drops_the_untouched_task_it_filed() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        ev(3, AGENT, Op::TaskDrop { id }),
    ]));

    assert_eq!(state.tasks[&id].status, Status::Dropped);
}

#[test]
fn an_agent_drop_is_refused_before_the_door() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        old(3, AGENT, Op::TaskDrop { id }),
    ]));

    assert_eq!(state.tasks[&id].status, Status::Open);
}

#[test]
fn an_agent_drop_is_refused_after_someone_else_wrote_on_the_task() {
    let id = Ulid::generate();
    for who in [PERSON, OTHER] {
        let state = play(&log_of(vec![
            add(2, AGENT, id, false),
            update(3, who, id, plan("touched")),
            ev(4, AGENT, Op::TaskDrop { id }),
        ]));
        let task = &state.tasks[&id];
        assert!(task.others_wrote, "{who} wrote");
        assert_eq!(task.status, Status::Open, "{who} wrote");
    }
}

#[test]
fn the_agent_own_writes_do_not_count_as_others_wrote() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        update(3, AGENT, id, plan("renamed")),
        ev(4, AGENT, Op::TaskDrop { id }),
    ]));

    assert!(!state.tasks[&id].others_wrote);
    assert_eq!(state.tasks[&id].status, Status::Dropped);
}

#[test]
fn an_agent_cannot_drop_what_it_did_not_file_or_what_is_the_persons() {
    let id = Ulid::generate();
    // The person's own task.
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ev(3, AGENT, Op::TaskDrop { id }),
    ]));
    assert_eq!(state.tasks[&id].status, Status::Open);

    // Another agent's task.
    let state = play(&log_of(vec![
        add(2, OTHER, id, false),
        ev(3, AGENT, Op::TaskDrop { id }),
    ]));
    assert_eq!(state.tasks[&id].status, Status::Open);

    // Filed by itself for the person.
    let state = play(&log_of(vec![
        add(2, AGENT, id, true),
        ev(3, AGENT, Op::TaskDrop { id }),
    ]));
    assert_eq!(state.tasks[&id].status, Status::Open);
}

// --- Owner ops ---

fn hand_over(ms: i64, who: &str, id: TaskId) -> Event {
    ev(
        ms,
        who,
        Op::TaskOwner {
            id,
            d: Handing::to(true),
        },
    )
}

fn give(ms: i64, who: &str, id: TaskId) -> Event {
    ev(
        ms,
        who,
        Op::TaskOwner {
            id,
            d: Handing::to(false),
        },
    )
}

fn ask(ms: i64, who: &str, id: TaskId) -> Event {
    ev(
        ms,
        who,
        Op::TaskOwnerAsk {
            id,
            d: Resolve::new(Ulid::generate()),
        },
    )
}

fn unask(ms: i64, who: &str, id: TaskId) -> Event {
    ev(ms, who, Op::TaskOwnerUnask { id })
}

#[test]
fn an_agent_hands_its_own_task_to_the_person() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        hand_over(3, AGENT, id),
    ]));

    let task = &state.tasks[&id];
    assert_eq!(task.owner, Some(Owner::Person));
    assert!(task.for_person);
    assert!(!state.agents_own(task));
    let handed = task.handed.as_ref().expect("the hand is kept to be seen");
    assert_eq!(handed.by, DeviceId(AGENT.into()));
}

#[test]
fn an_agent_cannot_take_a_task_toward_itself_nor_hand_the_persons() {
    let id = Ulid::generate();
    // Toward itself, on the persons task.
    let state = play(&log_of(vec![add(2, PERSON, id, false), give(3, AGENT, id)]));
    assert_eq!(state.tasks[&id].owner, None);
    assert!(!state.agents_own(&state.tasks[&id]));

    // Toward itself, after handing the task over.
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        hand_over(3, AGENT, id),
        give(4, AGENT, id),
    ]));
    assert_eq!(state.tasks[&id].owner, Some(Owner::Person));

    // Handing over a task of the persons is no hand at all.
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        hand_over(3, AGENT, id),
    ]));
    assert_eq!(state.tasks[&id].owner, None);
    assert!(state.tasks[&id].handed.is_none());
}

#[test]
fn the_owner_ops_are_dropped_before_the_door() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        old(
            3,
            AGENT,
            Op::TaskOwner {
                id,
                d: Handing::to(true),
            },
        ),
    ]));
    assert_eq!(state.tasks[&id].owner, None);

    let person = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, person, false),
        old(
            3,
            AGENT,
            Op::TaskOwnerAsk {
                id: person,
                d: Resolve::new(Ulid::generate()),
            },
        ),
    ]));
    assert!(state.tasks[&person].owner_asked.is_none());
}

#[test]
fn an_agent_asks_for_a_task_of_the_person_and_only_once() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![add(2, PERSON, id, false), ask(3, AGENT, id)]));
    assert!(state.tasks[&id].owner_asked.is_some());
    assert!(!state.agents_own(&state.tasks[&id]));

    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ask(3, AGENT, id),
        ask(4, OTHER, id),
    ]));
    assert_eq!(
        state.tasks[&id].owner_asked.as_ref().unwrap().by,
        DeviceId(AGENT.into()),
        "the second ask is ignored while the first waits"
    );
}

#[test]
fn an_agent_cannot_ask_for_its_own_task_or_a_closed_one() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![add(2, AGENT, id, false), ask(3, OTHER, id)]));
    assert!(state.tasks[&id].owner_asked.is_none());

    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ev(3, PERSON, Op::TaskDone { id, filled: false }),
        ask(4, AGENT, id),
    ]));
    assert!(state.tasks[&id].owner_asked.is_none());
}

#[test]
fn keeping_the_task_ends_the_asking_for_good() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ask(3, AGENT, id),
        unask(4, PERSON, id),
        ask(5, AGENT, id),
    ]));

    let task = &state.tasks[&id];
    assert!(task.kept_mine);
    assert!(task.owner_asked.is_none(), "no more asks once it was kept");
}

#[test]
fn an_agent_unask_is_dropped_and_changes_nothing() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ask(3, AGENT, id),
        unask(4, AGENT, id),
    ]));

    let task = &state.tasks[&id];
    assert!(task.owner_asked.is_some());
    assert!(!task.kept_mine);
}

#[test]
fn an_unask_with_nothing_asked_keeps_nothing() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        unask(3, PERSON, id),
    ]));

    assert!(!state.tasks[&id].kept_mine);
}

#[test]
fn seeing_a_handed_task_clears_the_hand_and_keeps_nothing() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        hand_over(3, AGENT, id),
        unask(4, PERSON, id),
    ]));

    let task = &state.tasks[&id];
    assert!(task.handed.is_none());
    assert!(!task.kept_mine);
    assert_eq!(task.owner, Some(Owner::Person));
}

#[test]
fn giving_a_persons_task_to_the_agent_clears_the_ask_and_makes_it_theirs() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ask(3, AGENT, id),
        give(4, PERSON, id),
    ]));

    let task = &state.tasks[&id];
    assert_eq!(task.owner, Some(Owner::Agent));
    assert!(task.owner_asked.is_none());
    assert!(task.handed.is_none());
    assert!(
        state.agents_own(task),
        "a person-filed task given to the agent"
    );
    assert!(!task.for_person);
}

#[test]
fn the_agent_may_use_a_task_the_person_gave_it() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        give(3, PERSON, id),
        update(
            4,
            AGENT,
            id,
            TaskPatch {
                repeat: Some(Some(daily())),
                ..Default::default()
            },
        ),
        ev(5, AGENT, Op::TaskDrop { id }),
    ]));

    // `filed` stays the persons, so a drop (filed by the agent only) is refused.
    assert_eq!(state.tasks[&id].status, Status::Open);
    assert!(state.agents_own(&state.tasks[&id]));
}

#[test]
fn handing_back_to_the_person_clears_the_hand() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        hand_over(3, AGENT, id),
        give(4, PERSON, id),
    ]));

    let task = &state.tasks[&id];
    assert_eq!(task.owner, Some(Owner::Agent));
    assert!(task.handed.is_none());
    assert!(state.agents_own(task));
}

#[test]
fn a_task_the_person_kept_is_not_asked_again() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        ask(3, AGENT, id),
        unask(4, PERSON, id),
        ask(5, OTHER, id),
    ]));
    assert!(state.tasks[&id].owner_asked.is_none());
}

#[test]
fn the_owner_ops_are_optional_for_older_readers() {
    let id = Ulid::nil();
    assert!(
        Op::TaskOwner {
            id,
            d: Handing::to(true)
        }
        .is_optional()
    );
    assert!(
        Op::TaskOwnerAsk {
            id,
            d: Resolve::new(id)
        }
        .is_optional()
    );
    assert!(Op::TaskOwnerUnask { id }.is_optional());
}

// --- StepReorder ---

fn step_add(ms: i64, who: &str, id: TaskId, step: Ulid, order: &str) -> Event {
    ev(
        ms,
        who,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: "first".into(),
                order: order.into(),
            },
        },
    )
}

fn reorder(ms: i64, who: &str, id: TaskId, step: Ulid, order: &str) -> Event {
    ev(
        ms,
        who,
        Op::StepReorder {
            id,
            d: crate::event::StepReorder {
                step,
                order: order.into(),
            },
        },
    )
}

#[test]
fn an_agent_reorders_an_open_step_on_the_persons_task() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        step_add(3, PERSON, id, step, "a0"),
        reorder(4, AGENT, id, step, "b0"),
    ]));

    assert_eq!(state.tasks[&id].step(step).unwrap().order, "b0");
}

#[test]
fn an_agent_does_not_reorder_a_ticked_step_nor_before_the_door() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        step_add(3, PERSON, id, step, "a0"),
        ev(
            4,
            PERSON,
            Op::StepDone {
                id,
                d: StepRef { step },
            },
        ),
        reorder(5, AGENT, id, step, "b0"),
    ]));
    assert_eq!(state.tasks[&id].step(step).unwrap().order, "a0");

    let state = play(&log_of(vec![
        add(2, PERSON, id, false),
        step_add(3, PERSON, id, step, "a0"),
        old(
            4,
            AGENT,
            Op::StepReorder {
                id,
                d: crate::event::StepReorder {
                    step,
                    order: "b0".into(),
                },
            },
        ),
    ]));
    assert_eq!(state.tasks[&id].step(step).unwrap().order, "a0");
}

// --- Undo ---

fn undone(state: &mut State, one: &Event) {
    let held = state.clone();
    state.apply(one);
    let back = crate::undo::inverse(one, &held).expect("it can be undone");
    for (n, op) in back.into_iter().enumerate() {
        state.apply(&ev(500 + n as i64, PERSON, op));
    }
}

fn standing(state: &State, id: TaskId) -> (bool, bool, bool, bool, bool) {
    let task = &state.tasks[&id];
    (
        state.agents_own(task),
        task.for_person,
        task.handed.is_some(),
        task.owner_asked.is_some(),
        task.kept_mine,
    )
}

#[test]
fn undoing_a_hand_over_takes_the_task_back_to_the_agent() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![add(2, AGENT, id, false)]));
    let was = standing(&state, id);

    undone(&mut state, &hand_over(10, AGENT, id));

    assert_eq!(standing(&state, id), was);
}

#[test]
fn undoing_giving_a_task_returns_it_to_the_person() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![add(2, PERSON, id, false)]));
    let was = standing(&state, id);

    undone(&mut state, &give(10, PERSON, id));

    assert_eq!(standing(&state, id), was);
}

#[test]
fn undoing_giving_a_task_with_a_pending_ask_puts_the_ask_back() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![add(2, PERSON, id, false), ask(3, AGENT, id)]));
    let was = standing(&state, id);
    assert!(was.3);

    undone(&mut state, &give(10, PERSON, id));

    assert_eq!(standing(&state, id), was);
}

#[test]
fn undoing_an_ask_takes_it_off() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![add(2, PERSON, id, false)]));
    let was = standing(&state, id);

    undone(&mut state, &ask(10, AGENT, id));

    assert_eq!(standing(&state, id), was);
}

#[test]
fn undoing_keeping_a_task_puts_the_ask_back_and_not_kept() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![add(2, PERSON, id, false), ask(3, AGENT, id)]));
    let was = standing(&state, id);

    undone(&mut state, &unask(10, PERSON, id));

    assert_eq!(standing(&state, id), was);
}

#[test]
fn undoing_seeing_a_handed_task_puts_the_hand_back() {
    let id = Ulid::generate();
    let mut state = play(&log_of(vec![
        add(2, AGENT, id, false),
        hand_over(3, AGENT, id),
    ]));
    let was = standing(&state, id);
    assert!(was.2);

    undone(&mut state, &unask(10, PERSON, id));

    assert_eq!(standing(&state, id), was);
    assert_eq!(
        state.tasks[&id].handed.as_ref().unwrap().by,
        DeviceId(AGENT.into())
    );
}

// --- Story ---

fn chapters(events: &[Event], id: TaskId) -> Vec<String> {
    crate::story::story(events, id)
        .pages
        .iter()
        .map(|page| {
            serde_json::to_value(&page.chapter).unwrap()["chapter"]
                .as_str()
                .unwrap_or_default()
                .to_string()
        })
        .collect()
}

#[test]
fn the_story_writes_the_owner_chapters() {
    let (a, b) = (Ulid::generate(), Ulid::generate());
    let told = chapters(
        &log_of(vec![
            add(2, AGENT, a, false),
            hand_over(3, AGENT, a),
            give(4, PERSON, a),
        ]),
        a,
    );
    assert!(told.contains(&"handedtoperson".to_string()), "{told:?}");
    assert!(told.contains(&"handedtoagent".to_string()), "{told:?}");

    let told = chapters(
        &log_of(vec![
            add(2, PERSON, b, false),
            ask(3, AGENT, b),
            unask(4, PERSON, b),
        ]),
        b,
    );
    assert!(told.contains(&"ownerasked".to_string()), "{told:?}");
    assert!(told.contains(&"keptmine".to_string()), "{told:?}");
}

#[test]
fn the_story_mirrors_the_door_for_refused_owner_events() {
    let id = Ulid::generate();
    // An agent writing toward itself, and an unask, write no chapter.
    let told = chapters(
        &log_of(vec![
            add(2, PERSON, id, false),
            give(3, AGENT, id),
            ask(4, AGENT, id),
            unask(5, AGENT, id),
        ]),
        id,
    );
    assert!(!told.contains(&"handedtoagent".to_string()), "{told:?}");
    assert!(!told.contains(&"keptmine".to_string()), "{told:?}");
    assert!(told.contains(&"ownerasked".to_string()), "{told:?}");

    // Before the date even the ask is refused.
    let told = chapters(
        &log_of(vec![
            add(2, PERSON, id, false),
            old(
                3,
                AGENT,
                Op::TaskOwnerAsk {
                    id,
                    d: Resolve::new(Ulid::generate()),
                },
            ),
        ]),
        id,
    );
    assert!(!told.contains(&"ownerasked".to_string()), "{told:?}");

    // An ask on a task the agent owns is refused.
    let told = chapters(
        &log_of(vec![add(2, AGENT, id, false), ask(3, OTHER, id)]),
        id,
    );
    assert!(!told.contains(&"ownerasked".to_string()), "{told:?}");
}

#[test]
fn the_story_mirrors_the_door_for_a_drop_and_a_plan() {
    let id = Ulid::generate();
    let kept = chapters(
        &log_of(vec![
            add(2, AGENT, id, false),
            update(3, PERSON, id, plan("touched")),
            ev(4, AGENT, Op::TaskDrop { id }),
        ]),
        id,
    );
    let dropped = chapters(
        &log_of(vec![
            add(2, AGENT, id, false),
            ev(3, AGENT, Op::TaskDrop { id }),
        ]),
        id,
    );
    assert!(dropped.contains(&"dropped".to_string()), "{dropped:?}");
    assert!(!kept.contains(&"dropped".to_string()), "{kept:?}");

    // A plan on the person's task is told after the date and not before.
    let at_door = chapters(
        &log_of(vec![
            add(2, PERSON, id, false),
            update(3, AGENT, id, plan("x")),
        ]),
        id,
    );
    let early = chapters(
        &log_of(vec![
            add(2, PERSON, id, false),
            old(3, AGENT, Op::TaskUpdate { id, d: plan("x") }),
        ]),
        id,
    );
    assert!(at_door.len() > early.len(), "{at_door:?} / {early:?}");
}

// --- Mother rule ---

fn part(ms: i64, who: &str, id: TaskId, whole: TaskId, for_person: bool) -> Event {
    let mut d = crate::event::TaskAdd::new("a part", "a0");
    d.part_of = Some(whole);
    d.for_person = for_person;
    ev(ms, who, Op::TaskAdd { id, d })
}

fn not_doing(ms: i64, who: &str, id: TaskId) -> Event {
    ev(
        ms,
        who,
        Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()).as_word(true).dropping(true),
        },
    )
}

#[test]
fn closing_a_whole_closes_the_parts_an_agent_said_done_and_drops_the_rest() {
    let (whole, said, no, silent, mine) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let (step_said, step_plain) = (Ulid::generate(), Ulid::generate());
    let log = log_of(vec![
        add(2, AGENT, whole, false),
        part(3, AGENT, said, whole, false),
        part(4, AGENT, no, whole, false),
        part(5, AGENT, silent, whole, false),
        part(6, AGENT, mine, whole, true),
        step_add(7, AGENT, said, step_said, "a0"),
        step_add(8, AGENT, said, step_plain, "b0"),
        ev(
            9,
            AGENT,
            Op::StepSaid {
                id: said,
                d: StepRef { step: step_said },
            },
        ),
        word(10, AGENT, said),
        not_doing(11, AGENT, no),
    ]);
    let mut state = play(&log);
    assert_eq!(state.tasks[&mine].part_of, Some(whole));

    let now = jiff::Timestamp::now().in_tz("UTC").unwrap();
    let ops = state.completing(whole, now);
    for (n, op) in ops.into_iter().enumerate() {
        state.apply(&ev(100 + n as i64, PERSON, op));
    }

    assert_eq!(state.tasks[&whole].status, Status::Done);
    assert_eq!(state.tasks[&said].status, Status::Done);
    let ticked = state.tasks[&said].step(step_said).unwrap();
    assert!(ticked.done, "the said step is ticked");
    assert!(!state.tasks[&said].step(step_plain).unwrap().done);
    assert_eq!(state.tasks[&no].status, Status::Dropped);
    assert_eq!(state.tasks[&silent].status, Status::Dropped);
    assert_eq!(
        state.tasks[&mine].status,
        Status::Open,
        "the persons part stays"
    );
}

#[test]
fn a_persons_whole_drops_even_the_parts_set_apart_for_them() {
    let (whole, mine) = (Ulid::generate(), Ulid::generate());
    let mut state = play(&log_of(vec![
        add(2, PERSON, whole, false),
        part(3, AGENT, mine, whole, true),
    ]));

    let now = jiff::Timestamp::now().in_tz("UTC").unwrap();
    for (n, op) in state.completing(whole, now).into_iter().enumerate() {
        state.apply(&ev(100 + n as i64, PERSON, op));
    }

    assert_eq!(state.tasks[&mine].status, Status::Dropped);
}

#[test]
fn a_part_handed_to_the_person_stays_open_when_the_agent_whole_closes() {
    let (whole, handed) = (Ulid::generate(), Ulid::generate());
    let mut state = play(&log_of(vec![
        add(2, AGENT, whole, false),
        part(3, AGENT, handed, whole, false),
        hand_over(4, AGENT, handed),
    ]));
    assert!(state.tasks[&handed].left_to_person());

    let now = jiff::Timestamp::now().in_tz("UTC").unwrap();
    for (n, op) in state.completing(whole, now).into_iter().enumerate() {
        state.apply(&ev(100 + n as i64, PERSON, op));
    }

    assert_eq!(state.tasks[&handed].status, Status::Open);
}

fn daily() -> crate::model::Repeat {
    crate::model::Repeat::due(crate::model::Cadence {
        every: 1,
        unit: crate::model::Unit::Day,
    })
}

// --- Who dropped it ---

#[test]
fn a_drop_is_the_agents_or_the_persons_by_the_device_that_wrote_it() {
    let (mine, theirs) = (Ulid::generate(), Ulid::generate());
    let state = play(&log_of(vec![
        add(2, AGENT, mine, false),
        ev(3, AGENT, Op::TaskDrop { id: mine }),
        add(4, AGENT, theirs, false),
        ev(5, PERSON, Op::TaskDrop { id: theirs }),
    ]));

    assert_eq!(state.tasks[&mine].status, Status::Dropped);
    assert_eq!(state.tasks[&mine].dropped_by, Some(Owner::Agent));
    assert!(state.tasks[&mine].dropped_by_agent());
    assert_eq!(state.tasks[&theirs].status, Status::Dropped);
    assert_eq!(state.tasks[&theirs].dropped_by, Some(Owner::Person));
    assert!(!state.tasks[&theirs].dropped_by_agent());
}

#[test]
fn the_person_confirming_an_agents_not_doing_is_the_persons_drop() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        ev(3, PERSON, Op::TaskDrop { id }),
    ]));

    assert_eq!(state.tasks[&id].dropped_by, Some(Owner::Person));
}

#[test]
fn reopening_or_closing_a_dropped_task_clears_who_dropped_it() {
    let (a, b) = (Ulid::generate(), Ulid::generate());
    let state = play(&log_of(vec![
        add(2, AGENT, a, false),
        ev(3, AGENT, Op::TaskDrop { id: a }),
        add(4, AGENT, b, false),
        ev(5, AGENT, Op::TaskDrop { id: b }),
    ]));
    assert_eq!(state.tasks[&a].dropped_by, Some(Owner::Agent));

    let mut log = log_of(vec![
        add(2, AGENT, a, false),
        ev(3, AGENT, Op::TaskDrop { id: a }),
        add(4, AGENT, b, false),
        ev(5, AGENT, Op::TaskDrop { id: b }),
        ev(6, PERSON, Op::TaskReopen { id: a }),
        ev(
            7,
            PERSON,
            Op::TaskDone {
                id: b,
                filled: false,
            },
        ),
    ]);
    let state = play(&log);
    assert_eq!(state.tasks[&a].status, Status::Open);
    assert_eq!(state.tasks[&a].dropped_by, None);
    assert_eq!(state.tasks[&b].status, Status::Done);
    assert_eq!(state.tasks[&b].dropped_by, None);

    // Dropped again after the reopen, it reads as whoever dropped it then.
    log.push(ev(8, PERSON, Op::TaskDrop { id: a }));
    assert_eq!(play(&log).tasks[&a].dropped_by, Some(Owner::Person));
}

#[test]
fn an_old_log_with_an_agent_drop_still_leaves_the_task_dropped() {
    let id = Ulid::generate();
    let state = play(&log_of(vec![
        add(2, AGENT, id, false),
        ev(3, AGENT, Op::TaskDrop { id }),
    ]));

    assert_eq!(state.tasks[&id].status, Status::Dropped);
    assert!(state.tasks[&id].completed_at.is_some());
}
