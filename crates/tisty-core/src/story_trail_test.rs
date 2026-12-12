use super::*;
use crate::event::{
    LogAdd, Mark, PageChange, Paged, RecordAdd, Restage, StepAdd, StepRef, TaskAdd,
};
use ulid::Ulid;

fn at(seconds: i64) -> Timestamp {
    Timestamp::from_second(crate::door::ANY_TASK_FROM.as_second() + seconds).unwrap()
}

fn event(seconds: i64, op: Op) -> Event {
    Event::new(DeviceId("dev_here".into()), at(seconds), op)
}

fn born(id: TaskId, title: &str) -> Event {
    event(
        0,
        Op::TaskAdd {
            id,
            d: TaskAdd::new(title, "a0"),
        },
    )
}

fn step_added(seconds: i64, id: TaskId, step: StepId, text: &str) -> Event {
    event(
        seconds,
        Op::StepAdd {
            id,
            d: StepAdd {
                step,
                text: text.into(),
                order: format!("a{seconds}"),
            },
        },
    )
}

fn step_op(seconds: i64, step: StepId, make: fn(TaskId, StepRef) -> Op, id: TaskId) -> Event {
    event(seconds, make(id, StepRef { step }))
}

fn ticked(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepDone { id, d }, id)
}

fn unticked(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepUndone { id, d }, id)
}

fn said(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepSaid { id, d }, id)
}

fn dropped(seconds: i64, id: TaskId, step: StepId, why: &str) -> Event {
    event(
        seconds,
        Op::StepDrop {
            id,
            d: crate::event::StepDrop::new(step, why),
        },
    )
}

fn undropped(seconds: i64, id: TaskId, step: StepId) -> Event {
    step_op(seconds, step, |id, d| Op::StepUndrop { id, d }, id)
}

fn page_written(seconds: i64, id: TaskId, step: StepId) -> Event {
    event(
        seconds,
        Op::TaskPaged {
            id,
            d: Paged {
                section: crate::paged::step_section(step),
                change: PageChange::Written,
            },
        },
    )
}

fn noted(seconds: i64, id: TaskId, step: Option<StepId>, body: &str) -> Event {
    event(
        seconds,
        Op::TaskLog {
            id,
            d: LogAdd {
                step,
                ..LogAdd::new(Ulid::generate(), body)
            },
        },
    )
}

fn pr(record: Ulid, title: &str, stage: RecordStage) -> RecordAdd {
    RecordAdd::new(record, RecordKind::Pr, title, stage)
}

fn recorded(seconds: i64, id: TaskId, d: RecordAdd) -> Event {
    event(seconds, Op::TaskRecord { id, d })
}

fn restaged(seconds: i64, id: TaskId, record: Ulid, stage: RecordStage, why: &str) -> Event {
    event(
        seconds,
        Op::RecordStage {
            id,
            d: Restage {
                record,
                stage,
                why: Some(why.into()),
                branch: None,
                commit: None,
            },
        },
    )
}

fn chapters(story: &Story) -> Vec<&Chapter> {
    story.pages.iter().map(|page| &page.chapter).collect()
}

fn last(story: &Story) -> &Page {
    story.pages.last().unwrap()
}

#[test]
fn a_step_page_reads_as_the_steps_title_and_starts_it() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        page_written(2, id, step),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::StepWritten {
            text: "write it".into()
        }
    );
    assert_eq!(last(&told).step, Some(step));
    assert_eq!(last(&told).stage, Some(StepStage::Doing));
}

#[test]
fn writing_a_step_page_again_within_the_hour_folds_and_no_section_leaks() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        page_written(2, id, step),
        page_written(2 + 20 * 60, id, step),
    ];

    let told = story(&log, id);

    let written = told
        .pages
        .iter()
        .filter(|one| matches!(one.chapter, Chapter::StepWritten { .. }))
        .count();
    assert_eq!(written, 1, "{:?}", chapters(&told));
    assert!(told.pages.iter().all(|one| !matches!(
        &one.chapter,
        Chapter::SectionWritten { section } if section.starts_with("step:")
    )));
}

#[test]
fn a_step_page_on_another_step_does_not_fold() {
    let (id, one, two) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        page_written(3, id, one),
        page_written(4, id, two),
    ];

    let told = story(&log, id);

    assert_eq!(
        chapters(&told)[3..],
        [
            &Chapter::StepWritten {
                text: "write it".into()
            },
            &Chapter::StepWritten {
                text: "test it".into()
            }
        ]
    );
}

#[test]
fn the_stage_a_page_moved_its_step_to_is_told_on_the_page() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        said(2, id, step),
        ticked(3, id, step),
        unticked(4, id, step),
        dropped(5, id, step, "not needed"),
        undropped(6, id, step),
    ];

    let told = story(&log, id);
    let stages: Vec<_> = told.pages.iter().map(|one| one.stage).collect();

    assert_eq!(
        stages,
        [
            None,
            None,
            Some(StepStage::Said),
            Some(StepStage::Done),
            Some(StepStage::Todo),
            Some(StepStage::Discarded),
            Some(StepStage::Todo),
        ]
    );
    assert_eq!(
        told.pages[2].chapter,
        Chapter::Said {
            text: "write it".into()
        }
    );
    assert_eq!(
        told.pages[5].chapter,
        Chapter::StepDropped {
            text: "write it".into(),
            why: "not needed".into()
        }
    );
}

#[test]
fn a_first_note_on_a_pending_step_starts_it_and_a_second_does_not() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        noted(2, id, Some(step), "first words"),
        noted(3, id, Some(step), "more words"),
    ];

    let told = story(&log, id);

    assert!(matches!(told.pages[2].chapter, Chapter::Wrote { .. }));
    assert_eq!(told.pages[2].stage, Some(StepStage::Doing));
    assert_eq!(told.pages[2].step, Some(step));
    assert_eq!(told.pages[3].stage, None);
}

#[test]
fn a_page_carries_the_via_the_author_and_the_time_of_its_event() {
    let id = Ulid::generate();
    let mut word = noted(5, id, None, "hello");
    word.via = Some("claude-code".into());
    word.device = DeviceId("dev_other".into());

    let told = story(&[born(id, "ship it"), word], id);

    assert_eq!(told.pages[0].via, None);
    assert_eq!(last(&told).via.as_deref(), Some("claude-code"));
    assert_eq!(last(&told).by, DeviceId("dev_other".into()));
    assert_eq!(last(&told).at, at(5));
}

#[test]
fn a_record_is_told_with_what_it_carries_and_where_it_belongs() {
    let (id, step, record) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let full = RecordAdd {
        step: Some(step),
        url: Some("https://x.test/1".into()),
        why: Some("it fixes it".into()),
        branch: Some("fix/it".into()),
        commit: Some("abc123".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        recorded(2, id, full),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Recorded {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Open,
            url: Some("https://x.test/1".into()),
            why: Some("it fixes it".into()),
            branch: Some("fix/it".into()),
            commit: Some("abc123".into()),
        }
    );
    assert_eq!(last(&told).step, Some(step));
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_record_told_again_is_a_chapter_only_for_what_it_changed() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let first = RecordAdd {
        why: Some("it fixes it".into()),
        branch: Some("fix/it".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, first.clone()),
        recorded(2, id, first.clone()),
        recorded(
            3,
            id,
            RecordAdd {
                commit: Some("abc123".into()),
                ..first.clone()
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Open,
            changes: vec![RecordChange::Commit {
                from: None,
                to: Some("abc123".into()),
            }],
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_restage_with_a_why_tells_that_why() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, pr(record, "Fix", RecordStage::Open)),
        restaged(2, id, record, RecordStage::Failed, "ci is red"),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix".into(),
            stage: RecordStage::Failed,
            changes: vec![
                RecordChange::Stage {
                    from: RecordStage::Open,
                    to: RecordStage::Failed,
                },
                RecordChange::Why {
                    from: None,
                    to: Some("ci is red".into()),
                },
            ],
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_record_told_again_keeps_every_field_it_changed_a_cleared_why_too() {
    let (id, record, one, two) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let first = RecordAdd {
        step: Some(one),
        url: Some("https://x.test/1".into()),
        why: Some("it fixes it".into()),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "ship it"),
        recorded(3, id, first.clone()),
        recorded(
            4,
            id,
            RecordAdd {
                step: Some(two),
                title: "Fix it".into(),
                url: Some("https://x.test/2".into()),
                why: None,
                ..first
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Restaged {
            kind: RecordKind::Pr,
            title: "Fix it".into(),
            stage: RecordStage::Open,
            changes: vec![
                RecordChange::Title {
                    from: "Fix".into(),
                    to: "Fix it".into(),
                },
                RecordChange::Step {
                    from: Some(one),
                    to: Some(two),
                },
                RecordChange::Url {
                    from: Some("https://x.test/1".into()),
                    to: Some("https://x.test/2".into()),
                },
                RecordChange::Why {
                    from: Some("it fixes it".into()),
                    to: None,
                },
            ],
        }
    );
    assert_eq!(last(&told).step, Some(two));
}

#[test]
fn a_mark_on_a_record_is_told_by_its_title() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let log = vec![
        born(id, "ship it"),
        recorded(1, id, pr(record, "Fix", RecordStage::Open)),
        event(
            2,
            Op::TaskMark {
                id,
                d: Mark::new(record, true),
            },
        ),
    ];

    let told = story(&log, id);

    assert_eq!(
        last(&told).chapter,
        Chapter::Marked {
            text: "Fix".into(),
            on: true
        }
    );
    assert_eq!(last(&told).record, Some(record));
}

#[test]
fn a_mark_on_a_note_is_told_by_its_first_line_and_belongs_to_the_notes_step() {
    let (id, step, note) = (Ulid::generate(), Ulid::generate(), Ulid::generate());
    let mark = |seconds, on| {
        event(
            seconds,
            Op::TaskMark {
                id,
                d: Mark::new(note, on),
            },
        )
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, step, "write it"),
        event(
            2,
            Op::TaskLog {
                id,
                d: LogAdd {
                    step: Some(step),
                    ..LogAdd::new(note, "\n  Decided: keep the cache\nbecause it is cheap")
                },
            },
        ),
        mark(3, true),
        mark(4, false),
    ];

    let told = story(&log, id);

    let marks: Vec<&Page> = told
        .pages
        .iter()
        .filter(|page| matches!(page.chapter, Chapter::Marked { .. }))
        .collect();
    assert_eq!(marks.len(), 2, "{:?}", told.pages);
    assert_eq!(
        marks[0].chapter,
        Chapter::Marked {
            text: "Decided: keep the cache".into(),
            on: true
        }
    );
    assert_eq!(
        marks[1].chapter,
        Chapter::Marked {
            text: "Decided: keep the cache".into(),
            on: false
        }
    );
    assert_eq!(marks[0].step, Some(step));
    assert_eq!(marks[0].record, None);
}

#[test]
fn one_steps_trail_holds_only_its_pages_and_the_task_keeps_the_rest() {
    let (id, one, two, record) = (
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
        Ulid::generate(),
    );
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        noted(3, id, Some(one), "on the first"),
        noted(4, id, None, "on the task"),
        recorded(
            5,
            id,
            RecordAdd {
                step: Some(two),
                ..pr(record, "Fix", RecordStage::Open)
            },
        ),
        event(
            6,
            Op::TaskUpdate {
                id,
                d: crate::event::TaskPatch {
                    title: Some("ship it now".into()),
                    ..Default::default()
                },
            },
        ),
    ];

    let told = story(&log, id);

    let on_one: Vec<_> = told.on(Some(one)).map(|page| &page.chapter).collect();
    assert_eq!(on_one.len(), 2, "{on_one:?}");
    assert!(matches!(on_one[1], Chapter::Wrote { .. }));
    let on_two: Vec<_> = told.on(Some(two)).map(|page| &page.chapter).collect();
    assert_eq!(on_two.len(), 2, "{on_two:?}");
    assert!(matches!(on_two[1], Chapter::Recorded { .. }));
    let whole: Vec<_> = told.on(None).map(|page| &page.chapter).collect();
    assert_eq!(whole.len(), 3, "{whole:?}");
    assert!(matches!(whole[0], Chapter::Born { .. }));
    assert!(matches!(whole[1], Chapter::Wrote { .. }));
    assert!(matches!(whole[2], Chapter::Retitled { .. }));
}

#[test]
fn a_step_page_an_assistant_wrote_on_a_task_closed_to_it_is_no_chapter() {
    let (id, step) = (Ulid::generate(), Ulid::generate());
    let agent = DeviceId("dev_agent".into());
    let mut joined = event(
        1,
        Op::DeviceJoin {
            d: agent.clone(),
            k: Some(crate::event::DeviceKind::Agent),
            p: None,
        },
    );
    joined.device = agent.clone();
    let mut refused = [
        said(7, id, step),
        dropped(8, id, step, "closed to it"),
        page_written(9, id, step),
    ];
    for one in &mut refused {
        one.device = agent.clone();
    }
    let mut log = vec![
        joined,
        born(id, "ship it"),
        step_added(2, id, step, "write it"),
        event(5, Op::TaskDone { id, filled: false }),
    ];
    log.extend(refused);

    let told = story(&log, id);

    assert_eq!(told.pages.len(), 3, "{:?}", chapters(&told));
}

#[test]
fn a_record_moved_to_another_step_tells_its_move_on_the_step_it_lands_on() {
    let (id, record) = (Ulid::generate(), Ulid::generate());
    let (one, two) = (Ulid::generate(), Ulid::generate());
    let first = RecordAdd {
        step: Some(one),
        ..pr(record, "Fix", RecordStage::Open)
    };
    let log = vec![
        born(id, "ship it"),
        step_added(1, id, one, "write it"),
        step_added(2, id, two, "test it"),
        recorded(3, id, first.clone()),
        recorded(
            4,
            id,
            RecordAdd {
                step: Some(two),
                ..first
            },
        ),
        restaged(5, id, record, RecordStage::Failed, "ci is red"),
    ];

    let told = story(&log, id);

    let on = |step| {
        told.on(Some(step))
            .filter(|page| page.record == Some(record))
            .map(|page| &page.chapter)
            .collect::<Vec<_>>()
    };
    // The move names the step it lands on, and every later word on the record follows it there.
    let moved = on(two);
    assert_eq!(moved.len(), 2, "{moved:?}");
    assert!(matches!(
        moved[0],
        Chapter::Restaged { changes, .. }
            if changes.contains(&RecordChange::Step { from: Some(one), to: Some(two) })
    ));
    assert!(matches!(
        moved[1],
        Chapter::Restaged {
            stage: RecordStage::Failed,
            ..
        }
    ));
    let left = on(one);
    assert_eq!(left.len(), 1, "{left:?}");
    assert!(matches!(left[0], Chapter::Recorded { .. }));
}
