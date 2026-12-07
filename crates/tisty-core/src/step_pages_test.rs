use super::*;
use crate::event::{DeviceId, DocAdd, Op, StepAdd, TaskAdd};
use crate::model::StepStage;
use crate::{Paths, State, Store};

#[test]
fn a_step_page_name_reads_back_as_its_task_step_and_id() {
    let task = TaskId::from_parts(1, 7);
    let step = StepId::from_parts(2, 9);
    let under = crate::task_docs::id_at(task, 1);
    let file = step_file_at(task, 1, step, 1);
    let page = step_owned(&file).unwrap();
    assert_eq!((page.task, page.under), (task, under));
    let mut held = crate::model::Task::new(task, "T", "a0");
    held.steps.push(crate::model::Step {
        dropped: None,
        paged: false,
        id: step,
        text: "s".into(),
        done: false,
        order: "a".into(),
        by_agent: false,
        said: false,
    });
    assert_eq!(page.step_in(&held), Some(step));
    assert!(crate::docs::resolve(std::path::Path::new("docs"), &file).is_ok());
    assert_eq!(page.id, step_id_at(under, step, 1));
    assert_eq!(crate::task_docs::task_of_file(&file), Some(task));
    assert!(crate::task_docs::owned(&file).is_none());
}

#[test]
fn a_step_page_name_with_a_wrong_turn_or_a_foreign_shape_is_not_a_step_page() {
    let task = TaskId::from_parts(1, 7);
    let step = StepId::from_parts(2, 9);
    let first = step_file_at(task, 1, step, 1);
    let second = step_file_at(task, 1, step, 2);
    assert!(step_owned(&format!("{}000000", &first[..first.len() - 6])).is_none());
    assert!(step_owned("dev_a-0001").is_none());
    assert!(step_owned(&crate::task_docs::file_at(task, 1)).is_none());
    assert_ne!(
        step_owned(&first).unwrap().id,
        step_owned(&second).unwrap().id
    );
    assert_eq!(first, first.to_ascii_lowercase());
}

struct Room {
    _tmp: tempfile::TempDir,
    paths: Paths,
    store: Store,
    task: TaskId,
    step: StepId,
}

fn room() -> Room {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let mut store = Store::open(paths.store(), DeviceId("dev_a".into())).unwrap();
    let task = TaskId::generate();
    let step = StepId::generate();
    store
        .append(Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        })
        .unwrap();
    store
        .append(Op::StepAdd {
            id: task,
            d: StepAdd {
                step,
                text: "Book the vet".into(),
                order: "a".into(),
            },
        })
        .unwrap();
    Room {
        _tmp: tmp,
        paths,
        store,
        task,
        step,
    }
}

impl Room {
    fn state(&self) -> State {
        State::replay(&self.store.read_all().unwrap())
    }

    fn write(&mut self, body: &str) -> bool {
        let body = body.to_string();
        written_on_step(&self.paths, &mut self.store, self.task, self.step, |was| {
            Some(format!("{was}{body}"))
        })
        .unwrap()
    }

    fn events(&self) -> usize {
        self.store.read_all().unwrap().len()
    }
}

#[test]
fn the_first_words_on_a_step_make_the_task_s_words_and_the_step_s_page_in_one_batch() {
    let mut room = room();
    let before = room.events();

    assert!(room.write("Ask about the dose.\n"));

    let log = room.store.read_all().unwrap();
    let batch = &log[before..];
    assert_eq!(batch.len(), 3);
    assert!(batch[0].batch.is_some());
    assert!(batch.iter().all(|one| one.batch == batch[0].batch));
    assert!(matches!(&batch[0].op, Op::DocAdd { d, .. } if d.task_of == Some(room.task)));
    assert!(matches!(&batch[1].op, Op::DocAdd { d, .. } if d.step_of == Some(room.step)));
    let Op::TaskPaged { id, d } = &batch[2].op else {
        panic!("{:?}", batch[2].op);
    };
    assert_eq!(*id, room.task);
    assert_eq!(d.section, crate::paged::step_section(room.step));
    assert!(matches!(d.change, crate::event::PageChange::Written));

    let state = room.state();
    let words = crate::task_docs::of(&state, room.task).unwrap();
    let page = state.step_page(room.task, room.step).unwrap();
    assert_eq!(page.page_of, Some(words.id));
    assert_eq!(page.step_of, Some(room.step));
    let body = crate::docs::read(&room.paths.docs(), &page.file).unwrap();
    assert_eq!(body, "# Book the vet\nAsk about the dose.\n");
    let task = &state.tasks[&room.task];
    assert_eq!(
        task.stage_of(task.step(room.step).unwrap()),
        StepStage::Working
    );
}

#[test]
fn a_second_write_on_the_same_step_amends_its_page_and_never_makes_another() {
    let mut room = room();
    assert!(room.write("First.\n"));
    let before = room.events();

    assert!(room.write("Second.\n"));

    let log = room.store.read_all().unwrap();
    let added = log
        .iter()
        .filter(|one| matches!(&one.op, Op::DocAdd { d, .. } if d.step_of.is_some()))
        .count();
    assert_eq!(added, 1);
    let batch = &log[before..];
    assert!(matches!(&batch[0].op, Op::DocSaid { .. }), "{batch:?}");
    assert!(matches!(&batch[1].op, Op::TaskPaged { .. }));
    let state = room.state();
    let page = state.step_page(room.task, room.step).unwrap();
    let body = crate::docs::read(&room.paths.docs(), &page.file).unwrap();
    assert!(
        body.contains("First.") && body.contains("Second."),
        "{body}"
    );
}

#[test]
fn a_step_page_is_refused_on_a_closed_task_a_missing_step_a_routine_or_a_whole_with_parts() {
    let mut closed = room();
    closed
        .store
        .append(Op::TaskDone {
            id: closed.task,
            filled: false,
        })
        .unwrap();
    let before = closed.events();
    assert!(!closed.write("x\n"));
    assert_eq!(closed.events(), before);

    let mut room_ = room();
    let before = room_.events();
    let lost = written_on_step(
        &room_.paths,
        &mut room_.store,
        room_.task,
        StepId::generate(),
        |was| Some(was.to_string()),
    )
    .unwrap();
    assert!(!lost);
    assert_eq!(room_.events(), before);

    let mut routine = room();
    let mut d = TaskAdd::new("Water the plants", "a1");
    d.after = Some(TaskId::generate());
    let second = TaskId::generate();
    routine.store.append(Op::TaskAdd { id: second, d }).unwrap();
    let step = StepId::generate();
    routine
        .store
        .append(Op::StepAdd {
            id: second,
            d: StepAdd {
                step,
                text: "water".into(),
                order: "a".into(),
            },
        })
        .unwrap();
    let before = routine.events();
    let made = written_on_step(&routine.paths, &mut routine.store, second, step, |was| {
        Some(was.to_string())
    })
    .unwrap();
    assert!(!made);
    assert_eq!(routine.events(), before);

    let mut whole = room();
    let mut d = TaskAdd::new("A part", "a2");
    d.part_of = Some(whole.task);
    whole
        .store
        .append(Op::TaskAdd {
            id: TaskId::generate(),
            d,
        })
        .unwrap();
    let before = whole.events();
    assert!(!whole.write("x\n"));
    assert_eq!(whole.events(), before);
}

#[test]
fn a_step_page_stays_out_of_the_papers_but_a_page_hung_by_hand_under_the_words_stays_in() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    let state = room.state();
    let words = crate::task_docs::of(&state, room.task).unwrap().id;
    let page = state.step_page(room.task, room.step).unwrap().clone();
    let hand = DocId::generate();
    room.store
        .append(Op::DocAdd {
            id: hand,
            d: DocAdd {
                file: "dev_a-0001".into(),
                order: "a0".into(),
                page_of: Some(words),
                ..DocAdd::default()
            },
        })
        .unwrap();

    let state = room.state();
    let seen: Vec<DocId> = state.papers().map(|one| one.id).collect();
    assert_eq!(seen, vec![hand]);
    assert_eq!(state.of_a_task(&page), Some(room.task));
    assert_eq!(state.of_a_task(&state.docs[&words]), Some(room.task));
    assert_eq!(state.of_a_task(&state.docs[&hand]), None);
}

#[test]
fn a_step_page_file_maps_back_to_its_task_and_goes_to_the_archive_with_it() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    let state = room.state();
    let page = state.step_page(room.task, room.step).unwrap().clone();
    assert_eq!(
        crate::task_docs::behind(&state).get(&page.file),
        Some(&room.task)
    );
    assert!(!state.held_away(&page));

    room.store
        .append(Op::TaskDone {
            id: room.task,
            filled: false,
        })
        .unwrap();
    assert!(room.state().held_away(&page));

    room.store.append(Op::TaskReopen { id: room.task }).unwrap();
    assert!(!room.state().held_away(&page));
}

#[test]
fn a_step_page_deleted_leaves_its_name_and_id_behind_so_the_next_one_takes_the_next_turn() {
    let mut room = room();
    assert!(room.write("One.\n"));
    let first = room
        .state()
        .step_page(room.task, room.step)
        .unwrap()
        .clone();
    room.store.append(Op::DocDelete { id: first.id }).unwrap();

    assert!(room.write("Two.\n"));

    let state = room.state();
    let again = state.step_page(room.task, room.step).unwrap();
    assert_ne!(again.id, first.id);
    assert!(again.file.ends_with("000002"), "{}", again.file);
    assert_eq!(step_owned(&again.file).unwrap().id, again.id);
}

#[test]
fn a_step_is_kept_by_its_page_a_drop_a_note_or_a_record_and_by_nothing_else() {
    let mut room = room();
    let other = StepId::generate();
    room.store
        .append(Op::StepAdd {
            id: room.task,
            d: StepAdd {
                step: other,
                text: "Pay".into(),
                order: "b".into(),
            },
        })
        .unwrap();
    let task = |room: &Room| room.state().tasks[&room.task].clone();
    assert!(!task(&room).step_kept(room.step));

    assert!(room.write("Words.\n"));
    assert!(task(&room).step_kept(room.step));
    assert!(!task(&room).step_kept(other));

    let mut log = crate::event::LogAdd::new(Ulid::generate(), "Called them");
    log.step = Some(other);
    room.store
        .append(Op::TaskLog {
            id: room.task,
            d: log,
        })
        .unwrap();
    assert!(task(&room).step_kept(other));

    let again = StepId::generate();
    room.store
        .append(Op::StepAdd {
            id: room.task,
            d: StepAdd {
                step: again,
                text: "Drop".into(),
                order: "c".into(),
            },
        })
        .unwrap();
    assert!(!task(&room).step_kept(again));
    room.store
        .append(Op::StepDrop {
            id: room.task,
            d: crate::event::StepDrop::new(again, "No longer needed"),
        })
        .unwrap();
    assert!(task(&room).step_kept(again));

    let recorded = StepId::generate();
    room.store
        .append(Op::StepAdd {
            id: room.task,
            d: StepAdd {
                step: recorded,
                text: "Ship".into(),
                order: "d".into(),
            },
        })
        .unwrap();
    let mut record = crate::event::RecordAdd::new(
        Ulid::generate(),
        crate::model::RecordKind::Pr,
        "A fix",
        crate::model::RecordStage::Open,
    );
    record.step = Some(recorded);
    room.store
        .append(Op::TaskRecord {
            id: room.task,
            d: record,
        })
        .unwrap();
    assert!(task(&room).step_kept(recorded));
}
