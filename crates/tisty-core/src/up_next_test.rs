use super::*;
use crate::event::DeviceId;
use crate::model::{Marked, TaskId};
use crate::state::State;
use ulid::Ulid;

fn step(text: &str, order: &str) -> Step {
    Step {
        id: Ulid::generate(),
        text: text.into(),
        order: order.into(),
        ..Step::default()
    }
}

fn record(step: StepId, kind: RecordKind, stage: RecordStage) -> Record {
    Record {
        id: Ulid::generate(),
        step: Some(step),
        kind,
        title: "one".into(),
        url: None,
        stage,
        why: None,
        repo: None,
        branch: None,
        commit: None,
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn marked() -> Marked {
    Marked {
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

fn task(texts: &[&str]) -> Task {
    let mut task = Task::new(TaskId::generate(), "Ship it", "a0");
    task.steps = texts
        .iter()
        .enumerate()
        .map(|(at, text)| step(text, &format!("a{at}")))
        .collect();
    task
}

fn first(task: &Task) -> Option<(StepId, Why)> {
    in_line(task).first().map(|one| match one.what {
        Ahead::Step(id) => (id, one.why),
    })
}

#[test]
fn with_nothing_on_it_the_first_open_step_is_up_next() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].done = true;

    assert_eq!(first(&task), Some((task.steps[1].id, Why::Todo)));
}

#[test]
fn a_failed_pull_request_goes_before_a_step_under_way() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].paged = true;
    let failing = task.steps[2].id;
    task.records
        .push(record(failing, RecordKind::Pr, RecordStage::Failed));

    assert_eq!(first(&task), Some((failing, Why::FailedPr)));
    task.records[0].stage = RecordStage::Fixed;
    assert_eq!(first(&task), Some((task.steps[0].id, Why::Doing)));
}

#[test]
fn a_marked_step_goes_first_and_a_discarded_one_never_counts() {
    let mut task = task(&["one", "two", "three"]);
    let marked_id = task.steps[2].id;
    task.marks.insert(marked_id, marked());

    assert_eq!(first(&task), Some((marked_id, Why::Important)));
    task.steps[2].dropped = Some(crate::model::Dropped {
        why: "not now".into(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    });
    assert_eq!(first(&task), Some((task.steps[0].id, Why::Todo)));
}

fn dropped() -> crate::model::Dropped {
    crate::model::Dropped {
        why: "not now".into(),
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        via: None,
    }
}

#[test]
fn an_open_issue_raises_its_step_and_a_pending_record_does_not() {
    let mut task = task(&["one", "two", "three"]);
    let id = task.steps[2].id;
    task.records
        .push(record(id, RecordKind::Pending, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::Doing)));

    task.records
        .push(record(id, RecordKind::Issue, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::OpenIssue)));

    task.records[1].stage = RecordStage::Solved;
    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_marked_open_record_raises_its_step_and_a_marked_merged_one_does_not() {
    let mut task = task(&["one", "two"]);
    let id = task.steps[1].id;
    let held = record(id, RecordKind::Pr, RecordStage::Open);
    task.marks.insert(held.id, marked());
    task.records.push(held);
    assert_eq!(first(&task), Some((id, Why::Important)));

    task.records[0].stage = RecordStage::Merged;
    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_record_with_no_step_raises_nothing() {
    let mut task = task(&["one", "two"]);
    let mut loose = record(task.steps[1].id, RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    task.marks.insert(loose.id, marked());
    task.records.push(loose);

    assert_eq!(first(&task), Some((task.steps[0].id, Why::Todo)));
}

#[test]
fn said_and_done_steps_are_never_in_line() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[0].done = true;
    task.steps[1].said = true;
    let ids: Vec<Ahead> = in_line(&task).iter().map(|one| one.what).collect();

    assert_eq!(ids, vec![Ahead::Step(task.steps[2].id)]);
}

#[test]
fn within_the_important_level_steps_keep_their_order() {
    let mut task = task(&["one", "two", "three", "four"]);
    let (one, three) = (task.steps[0].id, task.steps[2].id);
    task.records
        .push(record(three, RecordKind::Pr, RecordStage::Failed));
    task.marks.insert(one, marked());
    let line = in_line(&task);

    assert_eq!(line[0].what, Ahead::Step(one));
    assert_eq!(line[1].what, Ahead::Step(three));
    assert_eq!(line[1].why, Why::FailedPr);
    assert_eq!(line[2].why, Why::Todo);
}

#[test]
fn a_step_under_way_goes_before_a_todo_one() {
    let mut task = task(&["one", "two", "three"]);
    task.steps[2].paged = true;
    let line = in_line(&task);

    assert_eq!(line[0].what, Ahead::Step(task.steps[2].id));
    assert_eq!(line[0].why, Why::Doing);
    assert_eq!(line[1].why, Why::Todo);
}

#[test]
fn a_step_with_a_record_on_it_counts_as_under_way() {
    let mut task = task(&["one", "two"]);
    let id = task.steps[1].id;
    task.records
        .push(record(id, RecordKind::Pr, RecordStage::Open));

    assert_eq!(first(&task), Some((id, Why::Doing)));
}

#[test]
fn a_failed_pull_request_outranks_an_open_issue_and_a_mark_on_the_same_step() {
    let mut task = task(&["one"]);
    let id = task.steps[0].id;
    task.marks.insert(id, marked());
    assert_eq!(first(&task), Some((id, Why::Important)));

    task.records
        .push(record(id, RecordKind::Issue, RecordStage::Open));
    assert_eq!(first(&task), Some((id, Why::OpenIssue)));

    task.records
        .push(record(id, RecordKind::Pr, RecordStage::Failed));
    assert_eq!(first(&task), Some((id, Why::FailedPr)));
}

fn state_with(task: Task) -> (State, TaskId) {
    let id = task.id;
    let mut state = State::default();
    state.tasks.insert(id, task);
    (state, id)
}

#[test]
fn up_next_names_the_step_of_an_open_task_and_nothing_when_all_are_done() {
    let (mut state, id) = state_with(task(&["one", "two"]));
    let named = up_next(&state, &state.tasks[&id]).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
    assert_eq!(up_next_step(&state, &state.tasks[&id]).unwrap().text, "one");

    for step in &mut state.tasks.get_mut(&id).unwrap().steps {
        step.done = true;
    }
    assert!(up_next(&state, &state.tasks[&id]).is_none());
}

#[test]
fn up_next_is_none_for_a_closed_task() {
    let (mut state, id) = state_with(task(&["one"]));
    state.tasks.get_mut(&id).unwrap().status = crate::model::Status::Done;

    assert!(up_next(&state, &state.tasks[&id]).is_none());
    assert!(up_next_step(&state, &state.tasks[&id]).is_none());
}

#[test]
fn up_next_is_none_for_a_task_that_holds_parts() {
    let (mut state, id) = state_with(task(&["one"]));
    assert!(up_next(&state, &state.tasks[&id]).is_some());

    let mut part = Task::new(TaskId::generate(), "A part", "a1");
    part.part_of = Some(id);
    state.tasks.insert(part.id, part);

    assert!(up_next(&state, &state.tasks[&id]).is_none());
}

#[test]
fn a_discarded_step_is_never_in_line() {
    let mut task = task(&["one", "two"]);
    task.steps[0].dropped = Some(dropped());

    assert_eq!(first(&task), Some((task.steps[1].id, Why::Todo)));
}
