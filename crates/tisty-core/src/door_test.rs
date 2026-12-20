use ulid::Ulid;

use crate::event::{DeviceId, DeviceKind, Event, LogAdd, Op, StepAdd, StepRef, TaskAdd};
use crate::state::State;

fn agent() -> DeviceId {
    DeviceId("dev_agent".into())
}

fn ev(who: &DeviceId, op: Op) -> Event {
    Event::new(who.clone(), jiff::Timestamp::now(), op)
}

fn seated() -> State {
    let mut state = State::default();
    state.apply(&ev(
        &agent(),
        Op::DeviceJoin {
            d: agent(),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    ));
    state
}

fn task_by(state: &mut State, who: &DeviceId, for_person: bool) -> (Ulid, Ulid) {
    let id = Ulid::generate();
    let step = Ulid::generate();
    let mut d = TaskAdd::new("pay the rent", "a0");
    d.for_person = for_person;
    state.apply(&ev(who, Op::TaskAdd { id, d }));
    state.apply(&ev(
        who,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: "pay".into(),
                order: "a0".into(),
            },
        },
    ));
    (id, step)
}

fn note(id: Ulid) -> Op {
    Op::TaskLog {
        id,
        d: LogAdd::new(Ulid::generate(), "a word"),
    }
}

#[test]
fn on_the_persons_task_an_assistant_may_leave_a_note_but_never_tick_its_steps() {
    let mut state = seated();
    let (id, step) = task_by(&mut state, &DeviceId("dev_laptop".into()), true);

    assert!(state.door_lets(&agent(), &note(id)));
    assert!(!state.door_lets(
        &agent(),
        &Op::StepDone {
            id,
            d: StepRef { step }
        }
    ));
}

#[test]
fn on_its_own_task_an_assistant_may_tick_a_step() {
    let mut state = seated();
    let (id, step) = task_by(&mut state, &agent(), false);

    assert!(state.door_lets(
        &agent(),
        &Op::StepDone {
            id,
            d: StepRef { step }
        }
    ));
}

#[test]
fn what_the_door_lets_is_what_the_replay_keeps() {
    let mut state = seated();
    let (id, step) = task_by(&mut state, &DeviceId("dev_laptop".into()), true);
    let tick = Op::StepDone {
        id,
        d: StepRef { step },
    };

    let said = state.door_lets(&agent(), &tick);
    state.apply(&ev(&agent(), tick));

    assert!(!said);
    assert!(!state.tasks[&id].steps[0].done);
}

#[test]
fn a_write_that_names_no_task_known_here_passes_the_door() {
    let state = seated();
    let add = Op::TaskAdd {
        id: Ulid::generate(),
        d: TaskAdd::new("new", "a0"),
    };

    assert!(state.door_lets(&agent(), &add));
    assert!(state.door_lets(&agent(), &note(Ulid::generate())));
}
