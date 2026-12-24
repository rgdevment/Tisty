use tisty_core::Op;
use tisty_core::event::{DeviceId, Event, ListAdd, TaskAdd, TaskMove};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;

fn kinds(of: &[&str]) -> Vec<String> {
    of.iter().map(|one| one.to_string()).collect()
}

fn both() -> BTreeSet<Layer> {
    [Layer::Tasks, Layer::Docs].into_iter().collect()
}

#[test]
fn nothing_is_heard_until_a_plugin_asks() {
    let hearing = Hearing::default();
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn a_wanted_kind_is_the_only_one_heard() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    assert!(hearing.any());
    assert_eq!(hearing.heard(&both()), vec!["tasks"]);
}

#[test]
fn both_wanted_kinds_are_heard_in_layer_order() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["docs", "tasks"]));
    assert_eq!(hearing.heard(&both()), vec!["tasks", "docs"]);
}

#[test]
fn a_wanted_kind_that_was_not_written_is_not_heard() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    let written: BTreeSet<Layer> = [Layer::Docs].into_iter().collect();
    assert!(hearing.heard(&written).is_empty());
}

#[test]
fn unknown_kinds_and_the_ones_the_window_derives_set_nothing() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["links", "sync", "nope", "TASKS", ""]));
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn an_empty_set_clears_what_was_wanted() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks", "docs"]));
    hearing.set(&[]);
    assert!(!hearing.any());
    assert!(hearing.heard(&both()).is_empty());
}

#[test]
fn setting_again_replaces_what_was_wanted() {
    let hearing = Hearing::default();
    hearing.set(&kinds(&["tasks"]));
    hearing.set(&kinds(&["docs"]));
    assert_eq!(hearing.heard(&both()), vec!["docs"]);
}

fn apply(state: &mut State, millis: i64, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(millis).unwrap(),
        op,
    ));
}

fn list(state: &mut State) -> ListId {
    let id = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    apply(state, 1, Op::ListAdd { id, d });
    id
}

fn task(state: &mut State, list: Option<ListId>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new("Buy milk", "a0");
    d.list = list;
    apply(state, 2, Op::TaskAdd { id, d });
    id
}

fn moved(state: &mut State, id: TaskId, list: Option<ListId>) {
    let d = TaskMove {
        list: Some(list),
        ..Default::default()
    };
    apply(state, 3, Op::TaskMove { id, d });
}

fn holding(granted: Vec<Grant>) -> Installed {
    Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        declared: granted.clone(),
        granted,
        guides: Default::default(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
        sealed_by: None,
    }
}

fn reading(reach: Reach) -> Installed {
    holding(vec![Grant {
        id: READS.to_owned(),
        required: true,
        reach,
        within: None,
    }])
}

fn reader() -> Installed {
    reading(Reach::Everything)
}

fn naming(tasks: &[TaskId]) -> Written {
    Written {
        layers: [Layer::Tasks].into_iter().collect(),
        tasks: tasks.iter().copied().collect(),
        ..Default::default()
    }
}

fn one(id: TaskId, change: Became) -> Option<Partly<TaskChange>> {
    Some(Partly {
        items: vec![TaskChange {
            id: id.to_string(),
            change,
        }],
        more: false,
    })
}

fn unsaid() -> Option<Partly<TaskChange>> {
    Some(Partly {
        items: Vec::new(),
        more: true,
    })
}

fn after(
    record: &Installed,
    state: &mut State,
    id: TaskId,
    write: impl FnOnce(&mut State),
) -> Option<Partly<TaskChange>> {
    let before = stands(state);
    write(state);
    told(record, &naming(&[id]), &before, &stands(state))
}

#[test]
fn a_task_that_was_not_there_is_told_as_created() {
    let mut state = State::default();
    let before = stands(&state);
    let id = task(&mut state, None);
    assert_eq!(
        told(&reader(), &naming(&[id]), &before, &stands(&state)),
        one(id, Became::Created)
    );
}

#[test]
fn a_task_moved_between_two_lists_in_reach_is_told_as_changed() {
    let mut state = State::default();
    let from = list(&mut state);
    let to = list(&mut state);
    let id = task(&mut state, Some(from));
    let said = after(&reader(), &mut state, id, |state| {
        moved(state, id, Some(to))
    });
    assert_eq!(said, one(id, Became::Changed));
}

#[test]
fn a_late_event_that_changes_nothing_in_state_is_told_as_changed() {
    let mut state = State::default();
    let id = task(&mut state, None);
    assert_eq!(
        after(&reader(), &mut state, id, |_| {}),
        one(id, Became::Changed)
    );
}

#[test]
fn a_task_closed_and_then_opened_again_is_told_as_closed_and_reopened() {
    let mut state = State::default();
    let id = task(&mut state, None);
    let closed = after(&reader(), &mut state, id, |state| {
        apply(state, 3, Op::TaskDone { id, filled: false });
    });
    assert_eq!(closed, one(id, Became::Closed));
    let reopened = after(&reader(), &mut state, id, |state| {
        apply(state, 4, Op::TaskReopen { id });
    });
    assert_eq!(reopened, one(id, Became::Reopened));
}

#[test]
fn a_task_deleted_hidden_or_dropped_is_told_as_removed() {
    type Gone = fn(TaskId) -> Op;
    let ways: [(&str, Gone); 3] = [
        ("deleted", |id| Op::TaskDelete { id }),
        ("hidden", |id| Op::TaskHide { id }),
        ("dropped", |id| Op::TaskDrop { id }),
    ];
    for (name, way) in ways {
        let mut state = State::default();
        let id = task(&mut state, None);
        let said = after(&reader(), &mut state, id, |state| apply(state, 3, way(id)));
        assert_eq!(said, one(id, Became::Removed), "{name}");
    }
}

#[test]
fn a_task_that_leaves_the_one_list_of_a_plugin_is_removed_and_one_that_enters_it_is_created() {
    let mut state = State::default();
    let mine = list(&mut state);
    let other = list(&mut state);
    let record = reading(Reach::List(mine.to_string()));
    let id = task(&mut state, Some(mine));

    let left = after(&record, &mut state, id, |state| {
        moved(state, id, Some(other));
    });
    assert_eq!(left, one(id, Became::Removed));
    let entered = after(&record, &mut state, id, |state| {
        moved(state, id, Some(mine));
    });
    assert_eq!(entered, one(id, Became::Created));
}

#[test]
fn a_task_out_of_reach_before_and_after_is_not_told() {
    let mut state = State::default();
    let mine = list(&mut state);
    let other = list(&mut state);
    let id = task(&mut state, Some(other));
    let said = after(
        &reading(Reach::List(mine.to_string())),
        &mut state,
        id,
        |state| apply(state, 3, Op::TaskDone { id, filled: false }),
    );
    assert_eq!(said, None);
}

#[test]
fn a_plugin_without_tasks_read_is_told_only_that_there_is_more() {
    let mut state = State::default();
    let id = task(&mut state, None);
    assert_eq!(
        after(&holding(Vec::new()), &mut state, id, |_| {}),
        unsaid()
    );
}

#[test]
fn an_unnamed_write_tells_only_that_there_is_more() {
    let mut state = State::default();
    let id = task(&mut state, None);
    let written = Written {
        unnamed: true,
        ..naming(&[id])
    };
    let stood = stands(&state);
    assert_eq!(told(&reader(), &written, &stood, &stood), unsaid());
}

#[test]
fn as_many_changes_as_fit_are_named_and_one_more_names_none() {
    let stood = Stood {
        open: true,
        folded: false,
        list: None,
    };
    let ids: Vec<TaskId> = (0..=MOST_CHANGES).map(|_| Ulid::generate()).collect();
    let now: Stands = ids.iter().map(|id| (*id, stood)).collect();
    let none = Stands::new();

    let full = told(&reader(), &naming(&ids[..MOST_CHANGES]), &none, &now).unwrap();
    assert_eq!(MOST_CHANGES, 200);
    assert_eq!(full.items.len(), 200);
    assert!(!full.more);
    assert_eq!(told(&reader(), &naming(&ids), &none, &now), unsaid());
}
