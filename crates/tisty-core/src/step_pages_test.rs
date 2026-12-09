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

    fn turn(&mut self, after: TaskId, text: &str) -> (TaskId, StepId) {
        let task = TaskId::generate();
        let step = StepId::generate();
        let mut d = TaskAdd::new("Rina's booster", "a1");
        d.after = Some(after);
        self.store.append(Op::TaskAdd { id: task, d }).unwrap();
        self.store
            .append(Op::StepAdd {
                id: task,
                d: StepAdd {
                    step,
                    text: text.into(),
                    order: "a".into(),
                },
            })
            .unwrap();
        (task, step)
    }

    fn write_on(&mut self, task: TaskId, step: StepId, body: &str) -> bool {
        let body = body.to_string();
        written_on_step(&self.paths, &mut self.store, task, step, |was| {
            Some(format!("{was}{body}"))
        })
        .unwrap()
    }

    fn does(&mut self, op: Op) {
        self.store.append(op).unwrap();
    }

    fn closed(&mut self, id: TaskId) {
        self.does(Op::TaskDone { id, filled: false });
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
        StepStage::Doing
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
fn a_step_page_is_refused_on_a_closed_task_and_on_a_missing_step() {
    let mut closed = room();
    closed
        .store
        .append(Op::TaskDone {
            id: closed.task,
            filled: false,
        })
        .unwrap();
    let before = closed.events();
    assert!(!closed.write(
        "x
"
    ));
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
}

#[test]
fn a_step_page_is_made_on_a_routine_s_turn_and_on_a_whole_with_parts() {
    let mut routine = room();
    let (second, step) = routine.turn(routine.task, "Water");
    assert!(routine.write_on(
        second, step, "x
"
    ));
    assert!(routine.state().step_page(second, step).is_some());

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
    assert!(whole.write(
        "x
"
    ));
    assert!(whole.state().step_page(whole.task, whole.step).is_some());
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

fn first_turn_words(state: &State) -> Vec<&crate::model::Kept> {
    state
        .docs
        .values()
        .filter(|one| one.task_of.is_some())
        .collect()
}

#[test]
fn writing_on_a_step_of_a_routine_s_second_turn_makes_its_page_under_the_first_turn_s_words() {
    let mut room = room();
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");

    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let words = first_turn_words(&state);
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].task_of, Some(room.task));
    let page = state.step_page(second, step).unwrap();
    assert_eq!(page.page_of, Some(words[0].id));
    assert_eq!(page.step_of, Some(step));
    assert_eq!(step_owned(&page.file).unwrap().task, room.task);
    assert_eq!(page.file, step_file_at(room.task, 1, step, 1));
    let body = crate::docs::read(&room.paths.docs(), &page.file).unwrap();
    assert_eq!(body, "# Water\nWords.\n");
    let last = room.store.read_all().unwrap().pop().unwrap();
    assert!(matches!(last.op, Op::TaskPaged { id, .. } if id == second));
    assert!(room.write_on(second, step, "More.\n"));
    assert_eq!(first_turn_words(&room.state()).len(), 1);
}

#[test]
fn the_page_of_a_second_turn_s_step_reads_back_as_the_id_it_was_made_with_and_finds_its_step() {
    let mut room = room();
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let kept = state.step_page(second, step).unwrap();
    let page = step_owned(&kept.file).unwrap();
    assert_eq!(page.id, kept.id);
    assert_eq!(page.step(&state), Some(step));
    assert_eq!(page.step_in(&state.tasks[&room.task]), None);
}

fn copied(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for one in std::fs::read_dir(from).unwrap() {
        let one = one.unwrap().path();
        let target = to.join(one.file_name().unwrap());
        match one.is_dir() {
            true => copied(&one, &target),
            false => {
                std::fs::copy(&one, &target).unwrap();
            }
        }
    }
}

#[test]
fn two_machines_that_make_the_same_second_turn_step_page_offline_end_with_one_page_and_one_words() {
    let mut first = room();
    first.closed(first.task);
    let (second, step) = first.turn(first.task, "Water");
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    copied(&first.paths.store(), &paths.store());
    let store = Store::open(paths.store(), DeviceId("dev_b".into())).unwrap();
    let mut other = Room {
        _tmp: tmp,
        paths,
        store,
        task: first.task,
        step: first.step,
    };

    assert!(first.write_on(second, step, "From a.\n"));
    assert!(other.write_on(second, step, "From b.\n"));
    copied(
        &other.paths.store().join("dev_b"),
        &first.paths.store().join("dev_b"),
    );

    let state = first.state();
    assert_eq!(first_turn_words(&state).len(), 1);
    let pages: Vec<_> = state
        .docs
        .values()
        .filter(|one| one.step_of == Some(step))
        .collect();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].file, step_file_at(first.task, 1, step, 1));
    assert_eq!(pages[0].page_of, Some(first_turn_words(&state)[0].id));
    assert_eq!(
        state.step_page(second, step).map(|one| one.id),
        Some(pages[0].id)
    );
}

#[test]
fn the_page_of_a_closed_turn_s_step_goes_to_the_archive_while_the_open_turn_s_page_stays_out() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let old = state.step_page(room.task, room.step).unwrap();
    let new = state.step_page(second, step).unwrap();
    assert_eq!(
        state.turn_of_step_page(old).map(|one| one.id),
        Some(room.task)
    );
    assert_eq!(state.turn_of_step_page(new).map(|one| one.id), Some(second));
    assert!(state.closed_with_its_task(old));
    assert!(state.held_away(old));
    assert!(!state.closed_with_its_task(new));
    assert!(!state.held_away(new));
    assert!(!state.held_away(crate::task_docs::of(&state, room.task).unwrap()));

    room.closed(second);
    let state = room.state();
    assert!(state.held_away(state.step_page(second, step).unwrap()));
}

#[test]
fn the_page_of_a_hidden_turn_s_step_is_out_of_sight_though_another_turn_is_in_sight() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    room.does(Op::TaskHide { id: room.task });
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let old = state.step_page(room.task, room.step).unwrap().clone();
    let new = state.step_page(second, step).unwrap().clone();
    let words = crate::task_docs::of(&state, room.task).unwrap().id;
    assert!(!state.doc_in_sight(&old));
    assert!(state.doc_in_sight(&new));
    assert!(state.doc_in_sight(&state.docs[&words]));

    let mut seen = state.clone();
    seen.hung_out_of_sight();
    assert!(!seen.docs.contains_key(&old.id));
    assert!(seen.docs.contains_key(&new.id));
    assert!(seen.docs.contains_key(&words));
}

#[test]
fn the_page_of_a_first_turn_step_leads_to_the_first_turn_though_the_second_is_open() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let behind = crate::task_docs::behind(&state);
    let old = state.step_page(room.task, room.step).unwrap();
    let new = state.step_page(second, step).unwrap();
    let words = crate::task_docs::of(&state, room.task).unwrap();
    assert_eq!(behind.get(&old.file), Some(&room.task));
    assert_eq!(behind.get(&new.file), Some(&second));
    assert_eq!(behind.get(&words.file), Some(&second));
}

fn a_repeating_room() -> Room {
    let mut room = room();
    room.does(Op::TaskUpdate {
        id: room.task,
        d: crate::event::TaskPatch {
            date: Some(Some(crate::model::DateSpec::floating(
                jiff::civil::date(2026, 8, 4).at(9, 0, 0, 0),
                "Europe/Madrid",
            ))),
            repeat: Some(Some(crate::model::Repeat::due(crate::model::Cadence {
                every: 1,
                unit: crate::model::Unit::Week,
            }))),
            ..crate::event::TaskPatch::default()
        },
    });
    room
}

fn next_turn_of(state: &State, id: TaskId) -> &crate::model::Task {
    state
        .tasks
        .values()
        .find(|one| one.after == Some(id))
        .unwrap()
}

fn closed_by_the_round(room: &mut Room, id: TaskId) {
    let state = room.state();
    for op in state.completing(
        id,
        jiff::civil::date(2026, 8, 4)
            .at(21, 0, 0, 0)
            .to_zoned_datetime(jiff::tz::TimeZone::UTC)
            .unwrap(),
    ) {
        room.does(op);
    }
}

#[test]
fn a_new_turn_inherits_no_step_pages_records_or_marks_and_brings_a_dropped_step_back_pending() {
    let mut room = a_repeating_room();
    let dropped = StepId::generate();
    room.does(Op::StepAdd {
        id: room.task,
        d: StepAdd {
            step: dropped,
            text: "Skip".into(),
            order: "b".into(),
        },
    });
    assert!(room.write("Words.\n"));
    let record = Ulid::generate();
    let mut kept = crate::event::RecordAdd::new(
        record,
        crate::model::RecordKind::Pr,
        "A fix",
        crate::model::RecordStage::Open,
    );
    kept.step = Some(room.step);
    room.does(Op::TaskRecord {
        id: room.task,
        d: kept,
    });
    room.does(Op::TaskMark {
        id: room.task,
        d: crate::event::Mark::new(room.step, true),
    });
    room.does(Op::StepDrop {
        id: room.task,
        d: crate::event::StepDrop::new(dropped, "Not this week"),
    });
    assert!(room.state().tasks[&room.task].steps[1].dropped.is_some());

    let id = room.task;
    closed_by_the_round(&mut room, id);

    let state = room.state();
    let born = next_turn_of(&state, room.task);
    assert!(born.is_open());
    assert!(born.records.is_empty());
    assert!(born.marks.is_empty());
    assert_eq!(born.steps.len(), 2);
    assert!(
        born.steps
            .iter()
            .all(|one| one.dropped.is_none() && !one.paged && !one.done)
    );
    assert!(
        !state
            .docs
            .values()
            .any(|one| one.step_of.is_some_and(|step| born.step(step).is_some()))
    );
    assert!(state.step_page(room.task, room.step).is_some());
}

#[test]
fn a_routine_whose_first_turn_was_erased_still_names_finds_and_archives_the_page_of_a_step() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    room.does(Op::TaskDelete { id: room.task });
    assert!(!room.state().tasks.contains_key(&room.task));

    assert!(room.write_on(second, step, "Words.\n"));

    let state = room.state();
    let page = state.step_page(second, step).unwrap();
    assert_eq!(page.file, step_file_at(room.task, 1, step, 1));
    let own = step_owned(&page.file).unwrap();
    assert_eq!(own.task, room.task);
    assert_eq!(own.step(&state), Some(step));
    assert_eq!(own.id, page.id);
    assert_eq!(
        state.turn_of_step_page(page).map(|one| one.id),
        Some(second)
    );
    assert!(!state.held_away(page));
    assert_eq!(
        crate::task_docs::behind(&state).get(&page.file),
        Some(&second)
    );

    room.closed(second);
    let state = room.state();
    assert!(state.held_away(state.step_page(second, step).unwrap()));
}

fn the_next_turn_survives_a_reopen(touch: impl FnOnce(&mut Room, TaskId, StepId)) -> bool {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    touch(&mut room, second, step);
    let ops = room.state().reopening(room.task);
    assert!(matches!(ops[0], Op::TaskReopen { .. }));
    !ops.iter()
        .any(|op| matches!(op, Op::TaskDelete { id } if *id == second))
}

#[test]
fn reopening_a_turn_erases_the_next_one_only_while_nothing_was_done_on_it() {
    assert!(!the_next_turn_survives_a_reopen(|_, _, _| {}));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_that_holds_only_a_record() {
    assert!(the_next_turn_survives_a_reopen(|room, second, step| {
        let mut record = crate::event::RecordAdd::new(
            Ulid::generate(),
            crate::model::RecordKind::Pr,
            "A fix",
            crate::model::RecordStage::Open,
        );
        record.step = Some(step);
        room.does(Op::TaskRecord {
            id: second,
            d: record,
        });
    }));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_that_holds_only_a_mark() {
    assert!(the_next_turn_survives_a_reopen(|room, second, step| {
        room.does(Op::TaskMark {
            id: second,
            d: crate::event::Mark::new(step, true),
        });
    }));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_that_only_wrote_its_state() {
    assert!(the_next_turn_survives_a_reopen(|room, second, _| {
        let section = crate::task_state::headings()[0]
            .strip_prefix("## ")
            .unwrap()
            .to_string();
        room.does(Op::TaskPaged {
            id: second,
            d: crate::event::Paged {
                section,
                change: crate::event::PageChange::Written,
            },
        });
        assert!(room.state().tasks[&second].stated_at.is_some());
    }));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_that_holds_only_a_dropped_step() {
    assert!(the_next_turn_survives_a_reopen(|room, second, step| {
        room.does(Op::StepDrop {
            id: second,
            d: crate::event::StepDrop::new(step, "Not this time"),
        });
    }));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_that_holds_only_a_step_page() {
    assert!(the_next_turn_survives_a_reopen(|room, second, step| {
        assert!(room.write_on(second, step, "Words.\n"));
    }));
}

#[test]
fn reopening_a_turn_keeps_a_next_one_whose_page_was_taken_in_with_no_paged_event() {
    assert!(the_next_turn_survives_a_reopen(|room, second, step| {
        let state = room.state();
        let words = crate::task_docs::of(&state, room.task).unwrap().id;
        let file = step_file_at(room.task, 1, step, 1);
        room.does(Op::DocAdd {
            id: step_owned(&file).unwrap().id,
            d: DocAdd {
                file,
                order: "a0".into(),
                page_of: Some(words),
                step_of: Some(step),
                ..DocAdd::default()
            },
        });
        assert!(!room.state().tasks[&second].steps[0].paged);
    }));
}

#[test]
fn a_turn_deleted_takes_its_step_pages_away_and_leaves_the_routine_s_words_and_the_other_pages() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(second, step, "Words.\n"));
    let state = room.state();
    let old = state.step_page(room.task, room.step).unwrap().clone();
    let new = state.step_page(second, step).unwrap().clone();
    let words = crate::task_docs::of(&state, room.task).unwrap().clone();

    room.does(Op::TaskDelete { id: room.task });

    let state = room.state();
    assert!(!state.docs.contains_key(&old.id));
    assert!(state.shed.contains(&old.file));
    assert!(state.docs.contains_key(&words.id));
    assert!(!state.shed.contains(&words.file));
    assert!(state.docs.contains_key(&new.id));
    assert!(!state.shed.contains(&new.file));
}

#[test]
fn a_task_with_step_pages_that_becomes_a_routine_keeps_them_and_its_next_turn_starts_with_none() {
    let mut room = room();
    assert!(room.write("Words.\n"));
    let page = room.state().step_page(room.task, room.step).unwrap().id;
    room.does(Op::TaskUpdate {
        id: room.task,
        d: crate::event::TaskPatch {
            date: Some(Some(crate::model::DateSpec::floating(
                jiff::civil::date(2026, 8, 4).at(9, 0, 0, 0),
                "Europe/Madrid",
            ))),
            repeat: Some(Some(crate::model::Repeat::due(crate::model::Cadence {
                every: 1,
                unit: crate::model::Unit::Week,
            }))),
            ..crate::event::TaskPatch::default()
        },
    });

    let state = room.state();
    let kept = state.step_page(room.task, room.step).unwrap();
    assert_eq!(kept.id, page);
    assert!(!state.held_away(kept));
    assert!(state.doc_in_sight(kept));
    assert!(room.write("Again.\n"));

    let id = room.task;
    closed_by_the_round(&mut room, id);

    let state = room.state();
    let born = next_turn_of(&state, room.task);
    assert!(
        !state
            .docs
            .values()
            .any(|one| one.step_of.is_some_and(|step| born.step(step).is_some()))
    );
    assert!(state.held_away(state.step_page(room.task, room.step).unwrap()));
    let step = born.steps[0].id;
    let born = born.id;
    assert!(room.write_on(born, step, "Next.\n"));
    let state = room.state();
    assert_eq!(
        state.step_page(born, step).unwrap().file,
        step_file_at(room.task, 1, step, 1)
    );
}

#[test]
fn a_task_that_holds_parts_writes_on_its_own_steps_and_a_task_with_pages_that_gains_a_part_keeps_them()
 {
    let mut room = room();
    assert!(room.write("Words.\n"));
    let page = room.state().step_page(room.task, room.step).unwrap().id;
    let mut d = TaskAdd::new("A part", "a2");
    d.part_of = Some(room.task);
    let part = TaskId::generate();
    room.does(Op::TaskAdd { id: part, d });
    assert!(room.state().holds_parts(room.task));

    let state = room.state();
    let kept = state.step_page(room.task, room.step).unwrap();
    assert_eq!(kept.id, page);
    assert!(!state.held_away(kept));
    assert!(room.write("Still mine.\n"));
    assert_eq!(
        room.state()
            .docs
            .values()
            .filter(|one| one.step_of == Some(room.step))
            .count(),
        1
    );

    let other = StepId::generate();
    room.does(Op::StepAdd {
        id: room.task,
        d: StepAdd {
            step: other,
            text: "Pay".into(),
            order: "b".into(),
        },
    });
    assert!(room.write_on(room.task, other, "New.\n"));
    assert!(room.state().step_page(room.task, other).is_some());
}

#[test]
fn a_part_moved_to_another_task_keeps_its_step_pages_and_records() {
    let mut room = room();
    let part = TaskId::generate();
    let step = StepId::generate();
    let mut d = TaskAdd::new("A part", "a2");
    d.part_of = Some(room.task);
    room.does(Op::TaskAdd { id: part, d });
    room.does(Op::StepAdd {
        id: part,
        d: StepAdd {
            step,
            text: "Call".into(),
            order: "a".into(),
        },
    });
    let mut record = crate::event::RecordAdd::new(
        Ulid::generate(),
        crate::model::RecordKind::Pr,
        "A fix",
        crate::model::RecordStage::Open,
    );
    record.step = Some(step);
    room.does(Op::TaskRecord {
        id: part,
        d: record,
    });
    assert!(room.write_on(part, step, "Words.\n"));
    let page = room.state().step_page(part, step).unwrap().clone();
    let other = TaskId::generate();
    room.does(Op::TaskAdd {
        id: other,
        d: TaskAdd::new("Another whole", "a3"),
    });

    room.does(Op::TaskMove {
        id: part,
        d: crate::event::TaskMove {
            part_of: Some(Some(other)),
            ..crate::event::TaskMove::default()
        },
    });

    let state = room.state();
    assert_eq!(state.tasks[&part].part_of, Some(other));
    assert_eq!(state.tasks[&part].records.len(), 1);
    let kept = state.step_page(part, step).unwrap();
    assert_eq!(kept.id, page.id);
    assert_eq!(kept.file, page.file);
    assert_eq!(state.of_a_task(kept), Some(part));
    assert!(!state.held_away(kept));
    assert!(state.tasks[&part].step(step).unwrap().paged);
}

#[test]
fn erasing_a_routine_s_last_turn_names_its_step_pages_so_a_cache_caught_up_agrees_with_the_log() {
    let mut room = room();
    assert!(room.write(
        "Words.
"
    ));
    room.closed(room.task);
    let (second, step) = room.turn(room.task, "Water");
    assert!(room.write_on(
        second, step, "Words.
"
    ));
    room.closed(second);
    let cache = room.paths.cache().to_path_buf();
    crate::cache::project(&room.paths.store(), &cache).unwrap();
    let state = room.state();
    let page = state.step_page(second, step).unwrap().clone();
    let words = crate::task_docs::of(&state, room.task).unwrap().id;

    let ops = crate::task_docs::erased_with(&state, second);

    assert_eq!(ops.len(), 2, "{ops:?}");
    assert!(matches!(ops[0], Op::DocDelete { id } if id == page.id));
    room.store.append_batch(ops).unwrap();
    crate::cache::project(&room.paths.store(), &cache).unwrap();
    let cached = crate::cache::project(&room.paths.store(), &cache).unwrap();
    let replayed = room.state();
    assert!(!replayed.docs.contains_key(&page.id));
    assert!(replayed.docs.contains_key(&words));
    assert!(!cached.docs.contains_key(&page.id));
    assert_eq!(cached, replayed);
}

#[test]
fn erasing_a_plain_task_names_its_words_once_and_leaves_its_step_pages_to_them() {
    let mut room = room();
    assert!(room.write(
        "Words.
"
    ));
    room.closed(room.task);
    let state = room.state();
    let words = crate::task_docs::of(&state, room.task).unwrap().id;

    let ops = crate::task_docs::erased_with(&state, room.task);

    assert_eq!(ops.len(), 2, "{ops:?}");
    assert!(matches!(ops[0], Op::DocDelete { id } if id == words));
    room.store.append_batch(ops).unwrap();
    assert!(room.state().step_page(room.task, room.step).is_none());
}

#[test]
fn a_file_left_on_disk_without_its_doc_add_gives_way_to_the_first_write() {
    let mut room = room();
    let file = step_page_named(&room.state(), room.task, room.step).unwrap();
    let writer = crate::history::Writer::now(room.paths.data(), room.store.via());
    assert!(
        crate::docs::create_named_by(&room.paths.docs(), &writer, &file, "stale left\n").unwrap()
    );

    assert!(room.write("Fresh words.\n"));

    let state = room.state();
    let page = state.step_page(room.task, room.step).unwrap();
    assert_eq!(page.file, file);
    let body = crate::docs::read(&room.paths.docs(), &page.file).unwrap();
    assert_eq!(body, "# Book the vet\nFresh words.\n");
}

#[test]
fn a_step_page_made_says_nothing_to_the_trail_until_the_write_that_follows() {
    let mut room = room();
    let named = step_page_named(&room.state(), room.task, room.step).unwrap();

    let made = step_page_made(&room.paths, &mut room.store, room.task, room.step).unwrap();

    assert_eq!(made.as_deref(), Some(named.as_str()));
    let log = room.store.read_all().unwrap();
    assert!(
        !log.iter()
            .any(|one| matches!(&one.op, Op::TaskPaged { .. }))
    );
    assert!(room.state().step_page(room.task, room.step).is_some());
}

#[test]
fn a_step_page_is_named_before_it_exists_and_by_the_same_name_once_made() {
    let mut room = room();
    let before = step_page_named(&room.state(), room.task, room.step).unwrap();
    assert!(room.write("x\n"));
    let after = step_page_named(&room.state(), room.task, room.step).unwrap();
    assert_eq!(before, after);
    assert!(step_page_named(&room.state(), room.task, StepId::generate()).is_none());
}
