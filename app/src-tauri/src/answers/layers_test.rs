use super::*;
use tisty_core::event::{
    DeviceId, Event, LAYERED_FROM, LogAdd, Op, RecordAdd, StepAdd, StepDrop, StepRef, TaskAdd,
};
use tisty_core::model::{RecordStage, StepId};
use ulid::Ulid;

// The first second the core reads any task from; the build writes schema 19, so layered events carry theirs by hand.
const FROM: i64 = 1_794_441_600;

fn by(n: i64, op: Op) -> Event {
    let mut event = Event::new(
        DeviceId("dev_me".into()),
        jiff::Timestamp::from_second(FROM + n).unwrap(),
        op,
    );
    event.version = LAYERED_FROM;
    event
}

fn step(id: TaskId, n: i64, text: &str) -> (StepId, Event) {
    let step = Ulid::generate();
    let add = Op::StepAdd {
        id,
        d: StepAdd {
            step,
            text: text.into(),
            order: format!("a{n}"),
        },
    };
    (step, by(n, add))
}

fn record(id: TaskId, n: i64, step: Option<StepId>, kind: RecordKind, stage: RecordStage) -> Event {
    let mut d = RecordAdd::new(Ulid::generate(), kind, format!("record {n}"), stage);
    d.step = step;
    by(n, Op::TaskRecord { id, d })
}

fn layer(layers: &Layers, step: StepId) -> &StepLayer {
    let wanted = step.to_string();
    layers.steps.iter().find(|one| one.id == wanted).unwrap()
}

#[test]
fn a_task_this_store_never_held_has_no_layers() {
    let state = State::default();
    assert_eq!(layers_of(&state, TaskId::from_parts(1, 1)), None);
}

#[test]
fn a_task_without_steps_has_an_empty_list() {
    let id = TaskId::from_parts(5, 5);
    let state = State::replay(&[by(
        1,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        },
    )]);

    assert_eq!(
        layers_of(&state, id),
        Some(Layers {
            steps: vec![],
            up_next: vec![],
            closed_with: None
        })
    );
}

#[test]
fn each_step_tells_its_stage_and_its_open_records_apart() {
    let id = TaskId::from_parts(5, 5);
    let (idle, idle_add) = step(id, 2, "Idle");
    let (busy, busy_add) = step(id, 3, "Busy");
    let (ticked, ticked_add) = step(id, 4, "Ticked");
    let (dropped, dropped_add) = step(id, 5, "Dropped");
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        idle_add,
        busy_add,
        ticked_add,
        dropped_add,
        // open, failed and fixed count as open; merged and discarded do not
        record(id, 10, Some(busy), RecordKind::Pr, RecordStage::Open),
        record(id, 11, Some(busy), RecordKind::Pr, RecordStage::Failed),
        record(id, 12, Some(busy), RecordKind::Pr, RecordStage::Fixed),
        record(id, 13, Some(busy), RecordKind::Pr, RecordStage::Merged),
        record(id, 14, Some(busy), RecordKind::Pr, RecordStage::Discarded),
        record(id, 15, Some(busy), RecordKind::Issue, RecordStage::Open),
        record(id, 16, Some(busy), RecordKind::Issue, RecordStage::Solved),
        record(id, 17, Some(busy), RecordKind::Pending, RecordStage::Open),
        // a record on no step belongs to none of them
        record(id, 18, None, RecordKind::Pr, RecordStage::Open),
        by(
            20,
            Op::StepDone {
                id,
                d: StepRef { step: ticked },
            },
        ),
        by(
            21,
            Op::StepDrop {
                id,
                d: StepDrop::new(dropped, "Not needed"),
            },
        ),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(layers.steps.len(), 4);
    let one = layer(&layers, idle);
    assert_eq!(one.stage, StepStage::Todo);
    assert_eq!((one.prs, one.issues, one.pending, one.notes), (0, 0, 0, 0));
    assert!(one.page.is_none());

    let one = layer(&layers, busy);
    assert_eq!(one.stage, StepStage::Doing);
    assert_eq!((one.prs, one.issues, one.pending, one.notes), (3, 1, 1, 0));

    assert_eq!(layer(&layers, ticked).stage, StepStage::Done);
    assert_eq!(layer(&layers, dropped).stage, StepStage::Discarded);
}

#[test]
fn a_note_on_a_step_counts_for_that_step_alone_and_puts_it_in_progress() {
    let id = TaskId::from_parts(5, 5);
    let (noted, noted_add) = step(id, 2, "Noted");
    let (other, other_add) = step(id, 3, "Other");
    let on = |n: i64, step: Option<StepId>, body: &str| {
        let mut d = LogAdd::new(Ulid::generate(), body);
        d.step = step;
        by(n, Op::TaskLog { id, d })
    };
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        noted_add,
        other_add,
        on(10, Some(noted), "first"),
        on(11, Some(noted), "second"),
        on(12, Some(noted), "   "),
        on(13, None, "about the task"),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    let one = layer(&layers, noted);
    assert_eq!(one.notes, 2);
    assert_eq!(one.stage, StepStage::Doing);
    let one = layer(&layers, other);
    assert_eq!(one.notes, 0);
    assert_eq!(one.stage, StepStage::Todo);
}

#[test]
fn a_step_said_done_is_to_confirm_while_the_task_is_open() {
    let id = TaskId::from_parts(5, 5);
    let (said, said_add) = step(id, 2, "Said");
    let log = vec![
        by(
            1,
            Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            },
        ),
        said_add,
        by(
            3,
            Op::StepSaid {
                id,
                d: StepRef { step: said },
            },
        ),
    ];
    let state = State::replay(&log);

    assert_eq!(
        layer(&layers_of(&state, id).unwrap(), said).stage,
        StepStage::Said
    );
}

mod closing_words {
    use super::*;
    use tisty_core::event::{DocAdd, Said};

    fn kept_page(text: &str) -> (tempfile::TempDir, Session, TaskId) {
        let tmp = tempfile::tempdir().unwrap();
        let paths = tisty_core::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
        std::fs::create_dir_all(paths.docs()).unwrap();
        let mut session = Session::at(paths).unwrap();
        let id = Ulid::generate();
        session
            .commit(Op::TaskAdd {
                id,
                d: TaskAdd::new("Ship it", "a0"),
            })
            .unwrap();
        std::fs::write(session.paths.docs().join("d-0001.md"), text).unwrap();
        session
            .commit(Op::DocAdd {
                id: Ulid::generate(),
                d: DocAdd {
                    step_of: None,
                    file: "d-0001".into(),
                    order: "a0".into(),
                    made: None,
                    wrote: None,
                    by: None,
                    guest: false,
                    sown: false,
                    said: Some(Said::of(text)),
                    folder: None,
                    page_of: None,
                    task_of: Some(id),
                    edited: None,
                },
            })
            .unwrap();
        (tmp, session, id)
    }

    #[test]
    fn the_words_under_the_closing_heading_are_read_from_the_task_page() {
        let (_tmp, session, id) =
            kept_page("# Ship it\n\n## When it closes\n\n<!-- hint -->\nIt worked.\n\n## Steps\n");

        assert_eq!(
            closed_with(&session.state, &session.paths.docs(), id).as_deref(),
            Some("It worked.")
        );
    }

    #[test]
    fn a_page_without_them_says_nothing() {
        let (_tmp, session, id) = kept_page("# Ship it\n\n## Steps\n\n- one\n");

        assert_eq!(closed_with(&session.state, &session.paths.docs(), id), None);
    }

    #[test]
    fn a_task_without_a_page_says_nothing() {
        let (_tmp, session, _) = kept_page("# x\n");

        assert_eq!(
            closed_with(
                &session.state,
                &session.paths.docs(),
                TaskId::from_parts(9, 9)
            ),
            None
        );
    }
}

fn task_add(id: TaskId, n: i64) -> Event {
    by(
        n,
        Op::TaskAdd {
            id,
            d: TaskAdd::new("Ship it", "a0"),
        },
    )
}

fn note_on(id: TaskId, n: i64, step: StepId) -> Event {
    let mut d = LogAdd::new(Ulid::generate(), "working");
    d.step = Some(step);
    by(n, Op::TaskLog { id, d })
}

fn upnext(layers: &Layers) -> Vec<(String, AheadWhy)> {
    layers
        .up_next
        .iter()
        .map(|one| (one.step.clone(), one.why))
        .collect()
}

#[test]
fn a_failed_pr_on_a_later_step_goes_first() {
    let id = TaskId::from_parts(5, 5);
    let (first, first_add) = step(id, 2, "First");
    let (later, later_add) = step(id, 3, "Later");
    let log = vec![
        task_add(id, 1),
        first_add,
        later_add,
        record(id, 10, Some(later), RecordKind::Pr, RecordStage::Failed),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(
        upnext(&layers),
        vec![
            (later.to_string(), AheadWhy::FailedPr),
            (first.to_string(), AheadWhy::Todo),
        ]
    );
}

#[test]
fn the_line_is_cut_after_the_first_step_not_begun() {
    let id = TaskId::from_parts(5, 5);
    let (a, a_add) = step(id, 2, "A");
    let (b, b_add) = step(id, 3, "B");
    let (c, c_add) = step(id, 4, "C");
    let (d, d_add) = step(id, 5, "D");
    let log = vec![
        task_add(id, 1),
        a_add,
        b_add,
        c_add,
        d_add,
        note_on(id, 10, c),
        note_on(id, 11, d),
    ];
    let state = State::replay(&log);
    let layers = layers_of(&state, id).unwrap();

    assert_eq!(
        upnext(&layers),
        vec![
            (c.to_string(), AheadWhy::Doing),
            (d.to_string(), AheadWhy::Doing),
            (a.to_string(), AheadWhy::Todo),
        ]
    );
    assert!(!layers.up_next.iter().any(|one| one.step == b.to_string()));
}

#[test]
fn a_closed_task_names_nothing_next() {
    let id = TaskId::from_parts(5, 5);
    let (_, open_add) = step(id, 2, "Open");
    let log = vec![
        task_add(id, 1),
        open_add,
        by(5, Op::TaskDone { id, filled: false }),
    ];
    let state = State::replay(&log);

    assert!(layers_of(&state, id).unwrap().up_next.is_empty());
}

#[test]
fn a_task_holding_a_part_names_nothing_next() {
    let id = TaskId::from_parts(5, 5);
    let part = TaskId::from_parts(6, 6);
    let (_, open_add) = step(id, 2, "Open");
    let mut d = TaskAdd::new("A part", "a1");
    d.part_of = Some(id);
    let log = vec![
        task_add(id, 1),
        open_add,
        by(3, Op::TaskAdd { id: part, d }),
    ];
    let state = State::replay(&log);

    assert!(state.holds_parts(id));
    assert!(layers_of(&state, id).unwrap().up_next.is_empty());
}

#[test]
fn the_reason_is_written_camel_case() {
    let json = |why| {
        serde_json::to_string(&AheadStep {
            step: "s".into(),
            why,
        })
        .unwrap()
    };

    assert_eq!(json(AheadWhy::FailedPr), r#"{"step":"s","why":"failedPr"}"#);
    assert_eq!(
        json(AheadWhy::OpenIssue),
        r#"{"step":"s","why":"openIssue"}"#
    );
    assert_eq!(
        json(AheadWhy::Important),
        r#"{"step":"s","why":"important"}"#
    );
    assert_eq!(json(AheadWhy::Doing), r#"{"step":"s","why":"doing"}"#);
    assert_eq!(json(AheadWhy::Todo), r#"{"step":"s","why":"todo"}"#);
    let layers = Layers {
        steps: vec![],
        up_next: vec![],
        closed_with: None,
    };
    assert!(
        serde_json::to_string(&layers)
            .unwrap()
            .contains("\"upNext\":[]")
    );
}
