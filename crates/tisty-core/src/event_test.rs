use super::*;
use crate::model::{DateSpec, Priority, Tag};

fn at(ms: i64) -> jiff::Timestamp {
    jiff::Timestamp::from_millisecond(ms).unwrap()
}

fn id() -> Ulid {
    "01J8F2K3XQ0000000000000000".parse().unwrap()
}

fn add_event() -> Event {
    let mut d = TaskAdd::new("fix the failing checkout", "a0");
    d.date = Some(DateSpec::floating(
        "2026-08-05T10:00:00".parse().unwrap(),
        "America/Santiago",
    ));
    d.priority = Some(Priority::Do);
    d.tags = vec![Tag::new("work").unwrap(), Tag::new("urgent").unwrap()];

    Event::new(
        DeviceId("dev_a3f1".into()),
        at(1_754_320_931_482),
        Op::TaskAdd { id: id(), d },
    )
}

#[test]
fn an_event_fits_on_one_line() {
    let json = serde_json::to_string(&add_event()).unwrap();
    assert!(!json.contains('\n'), "{json}");
}

#[test]
fn round_trips() {
    let ev = add_event();
    let json = serde_json::to_string(&ev).unwrap();
    assert_eq!(ev, serde_json::from_str::<Event>(&json).unwrap());
}

#[test]
fn skips_empty_fields() {
    let ev = Event::new(
        DeviceId("dev_a3f1".into()),
        at(1),
        Op::TaskAdd {
            id: id(),
            d: TaskAdd::new("book a haircut", "a0"),
        },
    );
    let json = serde_json::to_string(&ev).unwrap();
    for absent in ["date", "deadline", "priority", "list", "tags", "reminders"] {
        assert!(
            !json.contains(absent),
            "'{absent}' should not appear in {json}"
        );
    }
}

#[test]
fn every_op_carries_its_entity_id() {
    let ops = [
        Op::TaskDone {
            id: id(),
            filled: false,
        },
        Op::TaskLog {
            id: id(),
            d: LogAdd::new(Ulid::generate(), "first attempt failed"),
        },
        Op::StepDone {
            id: id(),
            d: StepRef {
                step: Ulid::generate(),
            },
        },
        Op::ListArchive { id: id() },
    ];
    for op in ops {
        let ev = Event::new(DeviceId("dev_a3f1".into()), at(1), op);
        assert_eq!(ev.entity_id(), Some(id()));
    }
}

#[test]
fn the_list_of_known_operations_is_the_one_serde_accepts() {
    let stranger = r#"{"v":1,"ts":"2026-08-28T10:00:00Z","by":"dev_a","op":"task.bless"}"#;
    let complaint = serde_json::from_str::<Event>(stranger)
        .expect_err("an operation that does not exist cannot parse")
        .to_string();

    for name in KNOWN_OPS {
        assert!(
            complaint.contains(&format!("`{name}`")),
            "serde does not know `{name}`, but the reader forgives it as if it did"
        );
    }
    assert_eq!(
        complaint.matches('`').count() / 2,
        KNOWN_OPS.len() + 1,
        "serde accepts an operation the reader would treat as corruption"
    );
}

#[test]
fn a_patch_tells_a_conversion_from_a_conversion_taken_back() {
    let untouched: TaskPatch = serde_json::from_str("{}").unwrap();
    assert_eq!(untouched.read_as, None);

    let taken_back: TaskPatch = serde_json::from_str(r#"{"read_as": null}"#).unwrap();
    assert_eq!(taken_back.read_as, Some(None));

    let converted: TaskPatch = serde_json::from_str(r#"{"read_as": "story"}"#).unwrap();
    assert_eq!(converted.read_as, Some(Some(crate::Reading::Story)));

    let written = serde_json::to_string(&TaskPatch {
        read_as: Some(Some(crate::Reading::Trace)),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(written, r#"{"read_as":"trace"}"#);
}

#[test]
fn a_patch_carries_the_door_to_agents_only_when_it_moves() {
    let untouched: TaskPatch = serde_json::from_str("{}").unwrap();
    assert_eq!(untouched.open_to_agents, None);

    let opened: TaskPatch = serde_json::from_str(r#"{"open_to_agents": true}"#).unwrap();
    assert_eq!(opened.open_to_agents, Some(true));

    let written = serde_json::to_string(&TaskPatch {
        open_to_agents: Some(false),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(written, r#"{"open_to_agents":false}"#);
}

#[test]
fn patch_distinguishes_absent_from_null() {
    let untouched: TaskPatch = serde_json::from_str("{}").unwrap();
    assert_eq!(untouched.date, None);

    let cleared: TaskPatch = serde_json::from_str(r#"{"date":null}"#).unwrap();
    assert_eq!(cleared.date, Some(None));
}

#[test]
fn moving_out_of_a_list_is_not_the_same_as_not_moving() {
    let reordered: TaskMove = serde_json::from_str(r#"{"order":"a1"}"#).unwrap();
    assert_eq!(reordered.list, None);

    let to_inbox: TaskMove = serde_json::from_str(r#"{"list":null}"#).unwrap();
    assert_eq!(to_inbox.list, Some(None));
}

#[test]
fn a_body_is_cleared_only_by_an_explicit_null() {
    assert!(serde_json::from_str::<Body>("{}").is_err());

    for body in [None, Some("kept".to_string())] {
        let written = serde_json::to_string(&Body { body: body.clone() }).unwrap();
        assert_eq!(serde_json::from_str::<Body>(&written).unwrap().body, body);
    }
}

#[test]
fn sort_key_breaks_ties_by_device() {
    let a = Event::new(
        DeviceId("dev_0001".into()),
        at(1),
        Op::TaskDone {
            id: id(),
            filled: false,
        },
    );
    let b = Event::new(
        DeviceId("dev_0002".into()),
        at(1),
        Op::TaskDone {
            id: id(),
            filled: false,
        },
    );
    assert!(a.sort_key() < b.sort_key());
}

#[test]
fn op_names_are_the_documented_ones() {
    let cases = [
        (
            Op::TaskDone {
                id: id(),
                filled: false,
            },
            "task.done",
        ),
        (Op::TaskDrop { id: id() }, "task.drop"),
        (Op::ListArchive { id: id() }, "list.archive"),
        (
            Op::StepUndone {
                id: id(),
                d: StepRef {
                    step: Ulid::generate(),
                },
            },
            "task.step.undone",
        ),
    ];
    for (op, name) in cases {
        let json = serde_json::to_string(&op).unwrap();
        assert!(json.contains(&format!(r#""op":"{name}""#)), "{json}");
    }
}

#[test]
fn the_log_grows_by_appending() {
    let entries = ["first attempt failed", "an index was missing"];
    let events: Vec<_> = entries
        .iter()
        .enumerate()
        .map(|(i, body)| {
            Event::new(
                DeviceId("dev_a3f1".into()),
                at(i as i64 + 1),
                Op::TaskLog {
                    id: id(),
                    d: LogAdd::new(Ulid::generate(), *body),
                },
            )
        })
        .collect();

    let mut sorted = events.clone();
    sorted.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    assert_eq!(events, sorted);
}

fn made(op: Op) -> Op {
    Event::new(DeviceId("dev_a3f1".into()), at(1), op).op
}

#[test]
fn every_kind_of_prose_reaches_the_log_in_one_spelling() {
    let apart = "disen\u{0303}o";
    let together = "diseño";

    let kinds: Vec<(Op, String)> = vec![
        (
            Op::TaskAdd {
                id: id(),
                d: TaskAdd::new(apart, "a0"),
            },
            together.into(),
        ),
        (
            Op::TaskUpdate {
                id: id(),
                d: TaskPatch {
                    title: Some(apart.into()),
                    ..Default::default()
                },
            },
            together.into(),
        ),
        (
            Op::TaskDescribe {
                id: id(),
                d: Body {
                    body: Some(apart.into()),
                },
            },
            together.into(),
        ),
        (
            Op::TaskLog {
                id: id(),
                d: LogAdd::new(Ulid::generate(), apart),
            },
            together.into(),
        ),
        (
            Op::TaskLogEdit {
                id: id(),
                d: LogEdit {
                    entry: Ulid::generate(),
                    body: apart.into(),
                },
            },
            together.into(),
        ),
        (
            Op::StepAdd {
                id: id(),
                d: StepAdd {
                    step: Ulid::generate(),
                    text: apart.into(),
                    order: "a0".into(),
                },
            },
            together.into(),
        ),
        (
            Op::StepText {
                id: id(),
                d: StepText {
                    step: Ulid::generate(),
                    text: apart.into(),
                },
            },
            together.into(),
        ),
        (
            Op::ListAdd {
                id: id(),
                d: ListAdd {
                    name: apart.into(),
                    order: "a0".into(),
                    color: None,
                },
            },
            together.into(),
        ),
        (
            Op::ListRename {
                id: id(),
                d: Name { name: apart.into() },
            },
            together.into(),
        ),
    ];

    for (op, wanted) in kinds {
        let written = serde_json::to_string(&made(op)).unwrap();
        assert!(
            written.contains(&wanted),
            "a decomposed accent survived into {written}"
        );
        assert!(
            !written.contains("\\u0303"),
            "a bare combining mark reached the log: {written}"
        );
    }
}

#[test]
fn an_event_that_arrived_from_another_machine_is_written_untouched() {
    let theirs = Event {
        version: SCHEMA_VERSION,
        timestamp: at(1),
        device: DeviceId("dev_b7c2".into()),
        batch: None,
        undo: false,
        redo: false,
        seq: 0,
        op: Op::TaskAdd {
            id: id(),
            d: TaskAdd::new("disen\u{0303}o", "a0"),
        },
        optional: false,
        zone: None,
        via: None,
    };

    let read: Event = serde_json::from_str(&serde_json::to_string(&theirs).unwrap()).unwrap();

    assert_eq!(read, theirs);
}

#[test]
fn an_attachment_written_before_its_provenance_existed_still_reads() {
    let old =
        r#"{"op":"attach.kept","d":{"at":"attachments/a-12345678.png","sha256":"ab","bytes":3}}"#;
    let Op::AttachKept { d } = serde_json::from_str::<Op>(old).unwrap() else {
        panic!("not a kept attachment");
    };
    assert_eq!(d.came, None);

    let old = r#"{"op":"attach.retire","d":"attachments/a-12345678.png"}"#;
    let Op::AttachRetire { why, .. } = serde_json::from_str::<Op>(old).unwrap() else {
        panic!("not a retirement");
    };
    assert_eq!(why, None);
}

#[test]
fn provenance_is_written_only_when_there_is_some() {
    let bare = Op::AttachKept {
        d: Held::of("attachments/a-12345678.png".into(), "ab".into(), 3),
    };
    let line = serde_json::to_string(&bare).unwrap();
    assert!(!line.contains("came"), "{line}");

    let told = Op::AttachKept {
        d: Held {
            came: Some("window".into()),
            ..Held::of("attachments/a-12345678.png".into(), "ab".into(), 3)
        },
    };
    let line = serde_json::to_string(&told).unwrap();
    assert_eq!(serde_json::from_str::<Op>(&line).unwrap(), told);

    let retired = Op::AttachRetire {
        d: "attachments/a-12345678.png".into(),
        why: Some("joined".into()),
    };
    let line = serde_json::to_string(&retired).unwrap();
    assert!(line.contains(r#""why":"joined""#), "{line}");
}

#[test]
fn the_operations_of_the_cloud_and_of_sharing_come_back_whole_through_the_line() {
    let key = tisty_share_proto::identity::ShareKey::from_bytes(&[8; 32]);
    let seed = tisty_share_proto::seed::Seed::from_bytes(&[7; 32]);
    let ops = [
        Op::DeviceRelease { r: "1.34.1".into() },
        Op::CloudSealed {
            s: "store_one".into(),
            k: Some("key_a".into()),
        },
        Op::CloudSealed {
            s: "store_one".into(),
            k: None,
        },
        Op::IdeaFlag {
            id: id(),
            idea: crate::event::Idea {
                heading: "2026-11-12 09:40 · yellow".into(),
                text: "pan con masa madre".into(),
            },
            d: crate::event::Flag::new("ya es una tarea").because(Some("moved".into()), None),
        },
        Op::IdeaUnflag {
            id: id(),
            idea: crate::event::Idea {
                heading: "2026-11-12 09:40 · yellow".into(),
                text: "pan con masa madre".into(),
            },
        },
        Op::ShareKey { p: key.shown() },
        Op::ShareCertified {
            c: seed.root().certify(&key.public(), at(100)),
        },
        Op::ShareRevoked {
            r: seed.root().revoke(&key.public(), at(100)),
            machine: true,
        },
    ];
    for op in ops {
        let mut event = add_event();
        event.op = op;
        event.optional = event.op.is_optional();
        let line = serde_json::to_string(&event).unwrap();

        assert_eq!(
            serde_json::from_str::<Event>(&line).ok().as_ref(),
            Some(&event),
            "{line}"
        );
    }
}

#[test]
fn a_retired_operation_keeps_its_name_so_no_new_one_can_take_it() {
    for name in crate::event::RETIRED_OPS {
        assert!(!KNOWN_OPS.contains(name), "{name}");
    }
}

#[test]
fn an_agent_s_note_is_skipped_by_older_builds_and_never_stops_an_undo() {
    let op = Op::DocGist {
        id: id(),
        d: Gist {
            print: "print".into(),
            summary: "what it says".into(),
            notes: String::new(),
        },
    };
    assert!(op.is_optional());
    assert!(op.settles());
    assert!(!op.destroys());
    let ev = Event::new(DeviceId("dev_a3f1".into()), at(1), op);
    assert_eq!(ev.entity_id(), Some(id()));
    let said = serde_json::to_value(&ev).unwrap();
    assert_eq!(said["op"], "doc.gist");
    assert!(said["d"].get("notes").is_none(), "{said}");
}

#[test]
fn a_proposal_is_skipped_by_older_builds_and_never_stops_an_undo() {
    let op = Op::DocProposal {
        id: id(),
        d: crate::event::Proposal {
            body: Some("# Rules\n".into()),
            base: Some("print".into()),
            settles: None,
            taken: false,
        },
    };
    assert!(op.is_optional());
    assert!(op.settles());
    assert!(!op.destroys());
    let ev = Event::new(DeviceId("dev_a3f1".into()), at(1), op);
    assert_eq!(ev.entity_id(), Some(id()));
    let said = serde_json::to_value(&ev).unwrap();
    assert_eq!(said["op"], "doc.proposal");
    assert!(said["d"].get("settles").is_none(), "{said}");
}

#[test]
fn an_event_written_before_the_deeper_schema_is_held_to_four_levels_and_a_newer_one_to_six() {
    assert_eq!(deepest_for(DEEPER_FROM - 1), crate::model::DEEPEST_BEFORE);
    assert_eq!(deepest_for(DEEPER_FROM), crate::model::DEEPEST);
    assert_eq!(deepest_for(SCHEMA_VERSION), 6);
    assert_eq!(deepest_for(1), 4);
}

#[test]
fn a_pass_out_of_pick_up_is_skipped_by_older_builds_and_never_stops_an_undo() {
    let task = crate::TaskId::generate();
    let op = Op::RelayPass { task, seen: at(5) };
    assert!(op.is_optional());
    assert!(op.settles());
    assert!(!op.destroys());
    assert!(KNOWN_OPS.contains(&"relay.pass"));
    let ev = Event::new(DeviceId("dev_a3f1".into()), at(1), op);
    assert_eq!(ev.entity_id(), None);
    let said = serde_json::to_value(&ev).unwrap();
    assert_eq!(said["op"], "relay.pass");
    assert_eq!(said["task"], task.to_string());
    let back: Event = serde_json::from_value(said).unwrap();
    assert_eq!(back.op, ev.op);
}

#[test]
fn showing_a_task_again_is_skipped_by_older_builds_and_never_stops_an_undo() {
    let task = crate::TaskId::generate();
    let op = Op::RelayShow { task };
    assert!(op.is_optional());
    assert!(op.settles());
    assert!(!op.destroys());
    assert!(KNOWN_OPS.contains(&"relay.show"));
    let ev = Event::new(DeviceId("dev_a3f1".into()), at(1), op);
    assert_eq!(ev.entity_id(), None);
    let said = serde_json::to_value(&ev).unwrap();
    assert_eq!(said["op"], "relay.show");
    let back: Event = serde_json::from_value(said).unwrap();
    assert_eq!(back.op, ev.op);
}

fn layered_ops() -> Vec<Op> {
    let step = Ulid::generate();
    let record = Ulid::generate();
    vec![
        Op::StepDrop {
            id: id(),
            d: crate::event::StepDrop {
                at: Some(at(5)),
                by: Some(DeviceId("dev_b".into())),
                via: Some("cli".into()),
                ..crate::event::StepDrop::new(step, "not needed")
            },
        },
        Op::StepUndrop {
            id: id(),
            d: StepRef { step },
        },
        Op::TaskRecord {
            id: id(),
            d: crate::event::RecordAdd {
                step: Some(step),
                url: Some("https://x.test/1".into()),
                why: Some("why".into()),
                repo: Some("r".into()),
                branch: Some("b".into()),
                commit: Some("c".into()),
                gone: true,
                at: Some(at(5)),
                by: Some(DeviceId("dev_b".into())),
                via: Some("cli".into()),
                ..crate::event::RecordAdd::new(
                    record,
                    crate::model::RecordKind::Issue,
                    "Bug",
                    crate::model::RecordStage::Solved,
                )
            },
        },
        Op::RecordStage {
            id: id(),
            d: crate::event::Restage {
                record,
                stage: crate::model::RecordStage::Merged,
                why: Some("done".into()),
                branch: None,
                commit: None,
            },
        },
        Op::TaskMark {
            id: id(),
            d: crate::event::Mark {
                at: Some(at(5)),
                by: Some(DeviceId("dev_b".into())),
                via: Some("app".into()),
                ..crate::event::Mark::new(step, true)
            },
        },
    ]
}

#[test]
fn the_layered_operations_round_trip_under_their_own_names() {
    let names = [
        "task.step.drop",
        "task.step.undrop",
        "task.record",
        "task.record.stage",
        "task.mark",
    ];
    for (op, name) in layered_ops().into_iter().zip(names) {
        let ev = Event::new(DeviceId("dev_a".into()), at(1), op);
        let json = serde_json::to_string(&ev).unwrap();

        assert!(json.contains(&format!("\"op\":\"{name}\"")), "{json}");
        assert!(KNOWN_OPS.contains(&name));
        assert_eq!(ev, serde_json::from_str::<Event>(&json).unwrap());
        assert_eq!(ev.entity_id(), Some(id()));
    }
}

#[test]
fn the_layered_operations_leave_out_what_they_do_not_say() {
    let step = Ulid::generate();
    let plain = [
        Op::StepDrop {
            id: id(),
            d: crate::event::StepDrop::new(step, "no"),
        },
        Op::TaskMark {
            id: id(),
            d: crate::event::Mark::new(step, true),
        },
        Op::TaskRecord {
            id: id(),
            d: crate::event::RecordAdd::new(
                step,
                crate::model::RecordKind::Pr,
                "Fix",
                crate::model::RecordStage::Open,
            ),
        },
    ];
    for op in plain {
        let json = serde_json::to_string(&op).unwrap();
        for absent in ["\"at\"", "\"by\"", "\"via\"", "gone"] {
            assert!(!json.contains(absent), "{absent} in {json}");
        }
    }
}

#[test]
fn composing_cleans_the_words_a_drop_a_record_and_a_restage_carry() {
    let step = Ulid::generate();
    let apart = "cafe\u{301}";
    let together = "caf\u{e9}";

    let Op::StepDrop { d, .. } = (Op::StepDrop {
        id: id(),
        d: crate::event::StepDrop::new(step, apart),
    })
    .composed() else {
        panic!("not a drop");
    };
    assert_eq!(d.why, together);

    let record = crate::event::RecordAdd {
        why: Some(apart.into()),
        ..crate::event::RecordAdd::new(
            step,
            crate::model::RecordKind::Pr,
            apart,
            crate::model::RecordStage::Open,
        )
    };
    let Op::TaskRecord { d, .. } = (Op::TaskRecord {
        id: id(),
        d: record,
    })
    .composed() else {
        panic!("not a record");
    };
    assert_eq!(
        (d.title.as_str(), d.why.as_deref()),
        (together, Some(together))
    );

    let restage = crate::event::Restage {
        record: step,
        stage: crate::model::RecordStage::Failed,
        why: Some(apart.into()),
        branch: None,
        commit: None,
    };
    let Op::RecordStage { d, .. } = (Op::RecordStage {
        id: id(),
        d: restage,
    })
    .composed() else {
        panic!("not a restage");
    };
    assert_eq!(d.why.as_deref(), Some(together));
}

#[test]
fn the_stages_are_said_with_their_new_names() {
    use crate::model::{RecordStage, StepStage};
    fn said<T: serde::Serialize>(one: T) -> String {
        serde_json::to_string(&one).unwrap()
    }
    assert_eq!(said(StepStage::Todo), "\"todo\"");
    assert_eq!(said(StepStage::Doing), "\"doing\"");
    assert_eq!(said(StepStage::Done), "\"done\"");
    assert_eq!(said(StepStage::Said), "\"said\"");
    assert_eq!(said(StepStage::Discarded), "\"discarded\"");
    assert_eq!(said(RecordStage::Discarded), "\"discarded\"");
    assert!(serde_json::from_str::<RecordStage>("\"dropped\"").is_err());
    assert_eq!(
        serde_json::from_str::<RecordStage>("\"discarded\"").unwrap(),
        RecordStage::Discarded
    );
}

#[test]
fn a_restage_round_trips_with_its_branch_and_commit_and_omits_them_when_absent() {
    let record = Ulid::generate();
    let bare = Op::RecordStage {
        id: id(),
        d: crate::event::Restage {
            record,
            stage: crate::model::RecordStage::Merged,
            why: None,
            branch: None,
            commit: None,
        },
    };
    let json = serde_json::to_string(&bare).unwrap();
    assert!(
        !json.contains("branch") && !json.contains("commit"),
        "{json}"
    );
    assert_eq!(bare, serde_json::from_str::<Op>(&json).unwrap());

    let full = Op::RecordStage {
        id: id(),
        d: crate::event::Restage {
            record,
            stage: crate::model::RecordStage::Merged,
            why: None,
            branch: Some("fix/it".into()),
            commit: Some("abc123".into()),
        },
    };
    let json = serde_json::to_string(&full).unwrap();
    assert!(json.contains("\"branch\":\"fix/it\"") && json.contains("\"commit\":\"abc123\""));
    assert_eq!(full, serde_json::from_str::<Op>(&json).unwrap());
}

#[test]
fn an_unsigned_op_loses_the_persons_name_and_approval_and_nothing_else() {
    let said = Said::of("# Title\n\nbody").by(Some("Ana".into())).agreed();
    let said = Said {
        with_task_agreed: true,
        ..said
    };
    let kept = said.clone();
    let note = Op::DocSaid { id: id(), d: said }.unsigned();
    let Op::DocSaid { d, .. } = note else {
        panic!("not a note");
    };
    assert_eq!((d.by, d.agreed, d.with_task_agreed), (None, false, false));
    assert_eq!((d.title, d.print), (kept.title.clone(), kept.print.clone()));

    let added = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: Some("Ana".into()),
        said: Some(kept),
        file: "dev_a-1".into(),
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    let Op::DocAdd { d, .. } = (Op::DocAdd { id: id(), d: added }).unsigned() else {
        panic!("not an add");
    };
    let said = d.said.unwrap();
    assert_eq!((d.by, said.by, said.agreed), (None, None, false));
    assert!(!said.with_task_agreed);

    let lock = Op::DocLock { id: id() };
    assert_eq!(lock.clone().unsigned(), lock);
}
