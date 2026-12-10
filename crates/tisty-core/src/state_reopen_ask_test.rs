use super::*;
use crate::event::{DeviceId, Event, Resolve};
use ulid::Ulid;

fn at(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(crate::state::ANY_TASK_FROM.as_millisecond() + ms).unwrap()
}

fn ev(ms: i64, who: &str, op: Op) -> Event {
    Event::new(DeviceId(who.into()), at(ms), op)
}

fn with_an_agent() -> State {
    let mut state = State::default();
    state.apply(&ev(
        1,
        "dev_agent",
        Op::DeviceJoin {
            d: DeviceId("dev_agent".into()),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    ));
    state
}

fn ask(id: TaskId) -> Op {
    Op::TaskReopenAsk {
        id,
        d: Resolve::new(Ulid::generate()),
    }
}

fn closed_by_person(state: &mut State) -> TaskId {
    let id = Ulid::generate();
    state.apply(&ev(
        2,
        "mac0",
        Op::TaskAdd {
            id,
            d: crate::event::TaskAdd::new("send the form", "a0"),
        },
    ));
    state.apply(&ev(3, "mac0", Op::TaskDone { id, filled: false }));
    id
}

fn marked_by_agent(state: &mut State, id: TaskId) {
    state.apply(&ev(5, "mac0", Op::TaskReopen { id }));
    state.apply(&ev(
        6,
        "dev_agent",
        Op::TaskResolve {
            id,
            d: Resolve::new(Ulid::generate()).as_word(true),
        },
    ));
    state.apply(&ev(7, "mac0", Op::TaskDone { id, filled: false }));
}

#[test]
fn an_ask_lands_on_a_task_closed_as_done() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);

    state.apply(&ev(10, "dev_agent", ask(id)));

    let task = &state.tasks[&id];
    assert!(task.reopen_asked.is_some());
    assert_eq!(task.status, Status::Done);
    assert!(!task.left_closed);
}

#[test]
fn an_ask_on_an_open_task_is_ignored() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    state.apply(&ev(5, "mac0", Op::TaskReopen { id }));

    state.apply(&ev(10, "dev_agent", ask(id)));

    assert!(state.tasks[&id].reopen_asked.is_none());
}

#[test]
fn an_ask_on_a_dropped_task_is_ignored() {
    let mut state = with_an_agent();
    let id = Ulid::generate();
    state.apply(&ev(
        2,
        "mac0",
        Op::TaskAdd {
            id,
            d: crate::event::TaskAdd::new("old idea", "a0"),
        },
    ));
    state.apply(&ev(3, "mac0", Op::TaskDrop { id }));

    state.apply(&ev(10, "dev_agent", ask(id)));

    assert!(state.tasks[&id].reopen_asked.is_none());
}

#[test]
fn a_second_ask_is_ignored_while_the_first_waits() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    state.apply(&ev(10, "dev_agent", ask(id)));
    let first = state.tasks[&id].reopen_asked.clone();

    state.apply(&ev(20, "dev_agent", ask(id)));

    assert_eq!(state.tasks[&id].reopen_asked, first);
}

#[test]
fn reopening_clears_the_mark_and_the_ask_and_opens_the_task() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    marked_by_agent(&mut state, id);
    state.apply(&ev(10, "dev_agent", ask(id)));
    assert!(state.tasks[&id].resolved.is_some());

    for (n, op) in state.reopening(id).into_iter().enumerate() {
        state.apply(&ev(20 + n as i64, "mac0", op));
    }

    let task = &state.tasks[&id];
    assert!(task.is_open());
    assert!(task.resolved.is_none());
    assert!(task.reopen_asked.is_none());
    assert!(!task.left_closed);
}

#[test]
fn leaving_a_closed_task_closed_is_remembered_until_it_is_reopened() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    state.apply(&ev(10, "dev_agent", ask(id)));

    state.apply(&ev(20, "mac0", Op::TaskReopenUnask { id }));
    assert!(state.tasks[&id].reopen_asked.is_none());
    assert!(state.tasks[&id].left_closed);

    state.apply(&ev(40, "mac0", Op::TaskReopen { id }));
    assert!(!state.tasks[&id].left_closed);
}

#[test]
fn an_unask_with_nothing_asked_leaves_nothing_behind() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);

    state.apply(&ev(20, "mac0", Op::TaskReopenUnask { id }));

    assert!(!state.tasks[&id].left_closed);
}

#[test]
fn undoing_an_unask_puts_the_ask_back_as_it_was() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    state.apply(&ev(10, "dev_agent", ask(id)));
    let asked_before = state.tasks[&id].reopen_asked.clone();

    let before = state.clone();
    let unask = ev(20, "mac0", Op::TaskReopenUnask { id });
    state.apply(&unask);
    let back = crate::undo::inverse(&unask, &before).expect("an unask can be undone");
    for (n, op) in back.into_iter().enumerate() {
        state.apply(&ev(30 + n as i64, "mac0", op));
    }

    assert_eq!(state.tasks[&id].reopen_asked, asked_before);
    assert!(!state.tasks[&id].left_closed);
}

#[test]
fn undoing_an_ask_takes_it_off() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    let before = state.clone();
    let asking = ev(10, "dev_agent", ask(id));
    state.apply(&asking);

    let back = crate::undo::inverse(&asking, &before).expect("an ask can be undone");
    for (n, op) in back.into_iter().enumerate() {
        state.apply(&ev(30 + n as i64, "mac0", op));
    }

    assert!(state.tasks[&id].reopen_asked.is_none());
}

#[test]
fn undoing_a_reopening_gives_back_the_mark_and_the_pending_ask() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);
    marked_by_agent(&mut state, id);
    state.apply(&ev(10, "dev_agent", ask(id)));
    let mark = state.tasks[&id].resolved.clone();
    let asking = state.tasks[&id].reopen_asked.clone();
    assert!(mark.is_some() && asking.is_some());

    let mut backs = Vec::new();
    for (n, op) in state.reopening(id).into_iter().enumerate() {
        let one = ev(20 + n as i64, "mac0", op);
        let before = state.clone();
        state.apply(&one);
        backs.push(crate::undo::inverse(&one, &before).unwrap_or_default());
    }
    assert!(state.tasks[&id].is_open());
    assert!(state.tasks[&id].resolved.is_none());
    assert!(state.tasks[&id].reopen_asked.is_none());

    for (n, op) in backs.into_iter().rev().flatten().enumerate() {
        state.apply(&ev(100 + n as i64, "mac0", op));
    }

    let task = &state.tasks[&id];
    assert_eq!(task.status, Status::Done);
    assert_eq!(
        task.resolved.as_ref().map(|m| m.entry),
        mark.map(|m| m.entry)
    );
    assert_eq!(
        task.reopen_asked.as_ref().map(|m| m.entry),
        asking.map(|m| m.entry)
    );
}

#[test]
fn both_ops_are_optional_for_older_readers() {
    assert!(ask(Ulid::nil()).is_optional());
    assert!(Op::TaskReopenUnask { id: Ulid::nil() }.is_optional());
}

#[test]
fn an_ask_from_an_agent_device_is_admitted_on_the_persons_task() {
    let mut state = with_an_agent();
    let id = closed_by_person(&mut state);

    let one = ev(10, "dev_agent", ask(id));

    assert!(state.lets_agents(&state.tasks[&id], &one));
}

fn story_of(events: &[Event], id: TaskId) -> Vec<String> {
    crate::story::story(events, id)
        .pages
        .iter()
        .map(|page| serde_json::to_value(&page.chapter).unwrap()["chapter"].to_string())
        .collect()
}

#[test]
fn the_story_tells_an_ask_and_a_task_left_closed() {
    let id = Ulid::generate();
    let log = vec![
        ev(
            1,
            "dev_agent",
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
        ),
        ev(
            2,
            "mac0",
            Op::TaskAdd {
                id,
                d: crate::event::TaskAdd::new("send the form", "a0"),
            },
        ),
        ev(3, "mac0", Op::TaskDone { id, filled: false }),
        ev(10, "dev_agent", ask(id)),
        ev(20, "mac0", Op::TaskReopenUnask { id }),
    ];

    let told = story_of(&log, id);

    assert!(told.contains(&"\"reopenasked\"".to_string()), "{told:?}");
    assert!(told.contains(&"\"leftclosed\"".to_string()), "{told:?}");
}

#[test]
fn reopening_an_asked_task_is_a_reopened_chapter_and_not_left_closed() {
    let id = Ulid::generate();
    let log = vec![
        ev(
            2,
            "mac0",
            Op::TaskAdd {
                id,
                d: crate::event::TaskAdd::new("send the form", "a0"),
            },
        ),
        ev(3, "mac0", Op::TaskDone { id, filled: false }),
        ev(10, "mac0", ask(id)),
        ev(20, "mac0", Op::TaskReopen { id }),
        ev(21, "mac0", Op::TaskReopenUnask { id }),
    ];

    let told = story_of(&log, id);

    assert!(told.contains(&"\"reopened\"".to_string()), "{told:?}");
    assert!(!told.contains(&"\"leftclosed\"".to_string()), "{told:?}");
}
