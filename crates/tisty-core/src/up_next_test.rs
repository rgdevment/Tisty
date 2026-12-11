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
        Ahead::Part(_) => unreachable!("a task alone has no parts"),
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
fn a_part_of_the_persons_never_comes_up_and_the_own_step_does() {
    let (mut state, id) = state_with(task(&["one"]));
    let mut part = Task::new(TaskId::generate(), "A part", "a1");
    part.part_of = Some(id);
    state.tasks.insert(part.id, part);

    let named = up_next(&state, &state.tasks[&id]).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
}

#[test]
fn a_marked_note_never_changes_what_is_up_next() {
    let mut task = task(&["one", "two"]);
    let before = in_line(&task).len();
    let note = crate::model::LogEntry {
        id: Ulid::generate(),
        at: jiff::Timestamp::UNIX_EPOCH,
        tz: None,
        body: "Decided".into(),
        by: None,
        via: None,
        replaces: None,
        step: Some(task.steps[1].id),
    };
    let id = note.id;
    task.log.push(note);
    let unmarked = first(&task);

    task.marks.insert(id, marked());

    assert_eq!(in_line(&task).len(), before);
    assert_eq!(first(&task), unmarked);
    assert!(
        in_line(&task).iter().all(|one| one.why != Why::Important),
        "a marked note raised nothing"
    );
}

#[test]
fn a_discarded_step_is_never_in_line() {
    let mut task = task(&["one", "two"]);
    task.steps[0].dropped = Some(dropped());

    assert_eq!(first(&task), Some((task.steps[1].id, Why::Todo)));
}

fn with_part(texts: &[&str]) -> (State, TaskId, TaskId) {
    let (mut state, id) = state_with(task(&["own"]));
    let agent = DeviceId("dev_a".into());
    state.assistants.insert(agent.clone());
    state.tasks.get_mut(&id).unwrap().created_by = Some(agent.clone());
    let mut part = task(texts);
    part.created_by = Some(agent);
    part.part_of = Some(id);
    let part_id = part.id;
    state.tasks.insert(part_id, part);
    (state, id, part_id)
}

fn next(state: &State, id: TaskId) -> Option<InLine> {
    up_next(state, &state.tasks[&id])
}

#[test]
fn a_part_with_a_failed_pull_request_goes_before_an_own_step_to_do() {
    let (mut state, id, part) = with_part(&["one"]);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pr,
        RecordStage::Failed,
    ));

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Part(part));
    assert_eq!(named.why, Why::FailedPr);
    assert!(up_next_step(&state, &state.tasks[&id]).is_none());
}

#[test]
fn at_the_same_level_the_own_step_goes_before_the_part() {
    let (state, id, _) = with_part(&["one"]);

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Step(state.tasks[&id].steps[0].id));
    assert_eq!(line_of(&state, &state.tasks[&id]).len(), 2);
    assert_eq!(up_next_step(&state, &state.tasks[&id]).unwrap().text, "own");
}

#[test]
fn a_part_with_work_under_way_goes_before_an_own_step_to_do() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::Doing));
}

#[test]
fn a_part_of_the_persons_never_comes_up_however_urgent() {
    let (mut state, id, part) = with_part(&["one"]);
    let on = state.tasks[&part].steps[0].id;
    let held = state.tasks.get_mut(&part).unwrap();
    held.for_person = true;
    held.records
        .push(record(on, RecordKind::Pr, RecordStage::Failed));

    assert_eq!(
        next(&state, id).unwrap().what,
        Ahead::Step(state.tasks[&id].steps[0].id)
    );
}

#[test]
fn a_part_no_agent_filed_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().created_by = Some(DeviceId("dev_person".into()));
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;

    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_hidden_part_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    let held = state.tasks.get_mut(&part).unwrap();
    held.steps[0].paged = true;
    held.hidden = true;

    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_part_waiting_on_the_persons_word_or_already_closed_never_comes_up() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    let said = crate::model::Resolved {
        at: jiff::Timestamp::UNIX_EPOCH,
        by: DeviceId("dev_a".into()),
        entry: Ulid::generate(),
        via: None,
        drop: false,
        branch: None,
        pr: None,
    };
    state.tasks.get_mut(&part).unwrap().resolved = Some(said);
    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));

    let held = state.tasks.get_mut(&part).unwrap();
    held.resolved = None;
    held.status = crate::model::Status::Done;
    assert!(matches!(next(&state, id).unwrap().what, Ahead::Step(_)));
}

#[test]
fn a_part_with_no_open_steps_sits_at_todo_when_nothing_is_written_and_at_doing_when_it_is() {
    let (mut state, id, part) = with_part(&[]);
    state.tasks.get_mut(&id).unwrap().steps.clear();
    assert_eq!(
        next(&state, id).map(|one| (one.what, one.why)),
        Some((Ahead::Part(part), Why::Todo))
    );

    state.tasks.get_mut(&part).unwrap().records.push(record(
        Ulid::generate(),
        RecordKind::Pending,
        RecordStage::Open,
    ));
    state.tasks.get_mut(&part).unwrap().records[0].step = None;
    assert_eq!(next(&state, id).unwrap().why, Why::Doing);
}

fn tick_every_step(state: &mut State, part: TaskId) {
    let held = state.tasks.get_mut(&part).unwrap();
    for one in &mut held.steps {
        one.done = true;
    }
    held.retally();
}

#[test]
fn a_part_with_every_step_ticked_waits_behind_real_work_and_says_why() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);

    let own = state.tasks[&id].steps[0].id;
    let order: Vec<_> = line_of(&state, &state.tasks[&id])
        .into_iter()
        .map(|one| (one.what, one.why))
        .collect();
    assert_eq!(
        order,
        vec![
            (Ahead::Step(own), Why::Todo),
            (Ahead::Part(part), Why::SayDone)
        ]
    );
    assert_eq!(Why::SayDone.said(), "say_done");
    assert_eq!(Why::SayDone.level(), Level::SayDone);
    assert!(Level::Todo < Level::SayDone);
}

#[test]
fn it_comes_up_when_nothing_else_is_left() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();
    tick_every_step(&mut state, part);

    assert_eq!(
        next(&state, id).map(|one| (one.what, one.why)),
        Some((Ahead::Part(part), Why::SayDone))
    );
}

#[test]
fn a_ticked_part_with_a_failed_pull_request_on_a_ticked_step_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pr,
        RecordStage::Failed,
    ));

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::Doing));
}

#[test]
fn a_ticked_part_with_an_open_pending_item_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    tick_every_step(&mut state, part);
    let on = state.tasks[&part].steps[0].id;
    state.tasks.get_mut(&part).unwrap().records.push(record(
        on,
        RecordKind::Pending,
        RecordStage::Open,
    ));
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();

    let named = next(&state, id).unwrap();
    assert_eq!(named.what, Ahead::Part(part));
    assert_ne!(named.why, Why::SayDone);
}

#[test]
fn a_part_with_every_step_discarded_and_none_done_is_not_to_say_done() {
    let (mut state, id, part) = with_part(&["one"]);
    let held = state.tasks.get_mut(&part).unwrap();
    held.steps[0].dropped = Some(dropped());
    held.retally();
    state.tasks.get_mut(&id).unwrap().steps[0].done = true;
    state.tasks.get_mut(&id).unwrap().retally();

    let named = next(&state, id).unwrap();
    assert_ne!(named.why, Why::SayDone);
}

#[test]
fn a_failed_pull_request_on_no_step_of_the_part_raises_the_part() {
    let (mut state, id, part) = with_part(&["one"]);
    let mut loose = record(Ulid::generate(), RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(loose);

    let named = next(&state, id).unwrap();
    assert_eq!((named.what, named.why), (Ahead::Part(part), Why::FailedPr));
}

#[test]
fn an_open_issue_or_a_mark_on_a_loose_record_raises_the_part_and_a_closed_one_does_not() {
    let (mut state, id, part) = with_part(&["one"]);
    let mut issue = record(Ulid::generate(), RecordKind::Issue, RecordStage::Open);
    issue.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(issue);
    assert_eq!(next(&state, id).unwrap().why, Why::OpenIssue);

    state.tasks.get_mut(&part).unwrap().records[0].stage = RecordStage::Solved;
    assert_eq!(
        next(&state, id).unwrap().what,
        Ahead::Step(state.tasks[&id].steps[0].id)
    );

    let mut pending = record(Ulid::generate(), RecordKind::Pending, RecordStage::Open);
    pending.step = None;
    let held = state.tasks.get_mut(&part).unwrap();
    held.marks.insert(pending.id, marked());
    held.records.push(pending);
    assert_eq!(next(&state, id).unwrap().why, Why::Important);
}

#[test]
fn a_part_takes_the_best_of_its_first_step_and_its_loose_records() {
    let (mut state, id, part) = with_part(&["one"]);
    state.tasks.get_mut(&part).unwrap().steps[0].paged = true;
    let mut loose = record(Ulid::generate(), RecordKind::Pr, RecordStage::Failed);
    loose.step = None;
    state.tasks.get_mut(&part).unwrap().records.push(loose);

    assert_eq!(part_why(&state, &state.tasks[&part]), Some(Why::FailedPr));
    assert_eq!(next(&state, id).unwrap().what, Ahead::Part(part));
}
