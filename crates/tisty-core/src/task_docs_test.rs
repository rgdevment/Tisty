use super::{file_at, id_at, made, of, seed, task_in, task_of_file};
use crate::event::{DeviceId, Event, Op, TaskAdd};
use crate::state::State;
use ulid::Ulid;

fn applied(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

#[test]
fn a_task_names_its_document_the_same_way_everywhere_and_never_by_its_own_id() {
    let task = Ulid::from_string("01M563T6T541A3Q2PP5YQW5XK1").unwrap();

    assert_eq!(file_at(task, 1), "t_01m563t6t541a3q2pp5yqw5xk1-0001");
    assert!(crate::docs::resolve(std::path::Path::new("docs"), &file_at(task, 1)).is_ok());
    assert_eq!(task_of_file(&file_at(task, 2)), Some(task));
    assert_eq!(task_of_file("dev_a-0001"), None);
    assert_eq!(id_at(task, 1), id_at(task, 1));
    assert_ne!(id_at(task, 1), id_at(task, 2));
    assert_ne!(
        id_at(task, 1),
        task,
        "the document would answer to the task's permissions"
    );
}

#[test]
fn the_seed_names_its_task_and_reads_back() {
    let task = Ulid::generate();
    assert_eq!(task_in(&seed(task)), Some(task));
    assert_eq!(task_in("# Notes\n\nNo properties here.\n"), None);
    assert_eq!(task_in("---\ntask: not-an-id\n---\n"), None);
}

#[test]
fn a_document_made_twice_for_one_task_is_one_file_that_belongs_to_it() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );

    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    std::fs::write(
        room.path().join(format!("{}.md", file_at(task, 1))),
        format!("{}\nWords already written.\n", seed(task)),
    )
    .unwrap();
    let again = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();

    let body = crate::docs::read(room.path(), &file_at(task, 1)).unwrap();
    assert!(body.contains("Words already written."), "{body}");
    applied(&mut state, first);
    applied(&mut state, again);
    let kept = of(&state, task).expect("the task's document");
    assert_eq!(kept.task_of, Some(task));
    assert_eq!(kept.file, file_at(task, 1));
    assert_eq!(state.docs.len(), 1);
}

#[test]
fn a_document_made_again_after_its_delete_takes_the_next_turn_and_belongs_to_the_task() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, first);
    let gone = of(&state, task).unwrap().id;
    applied(&mut state, Op::DocDelete { id: gone });
    std::fs::remove_file(room.path().join(format!("{}.md", file_at(task, 1)))).unwrap();

    let again = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, again);

    let kept = of(&state, task).expect("the task's document again");
    assert_eq!(kept.file, file_at(task, 2));
    assert_eq!(kept.id, id_at(task, 2));
}

#[test]
fn a_second_making_keeps_what_was_built_on_the_first() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    let elsewhere = first.clone();
    applied(&mut state, first);
    let id = of(&state, task).unwrap().id;
    applied(&mut state, Op::DocArchive { id });

    applied(&mut state, elsewhere);

    assert!(
        of(&state, task).unwrap().archived,
        "the second making undid the first"
    );
}

#[test]
fn a_file_taken_in_before_its_making_gets_the_id_its_making_would_give() {
    let task = Ulid::generate();
    assert_eq!(
        super::owned(&file_at(task, 3)),
        Some((task, id_at(task, 3)))
    );
}

#[test]
fn only_the_name_a_making_writes_belongs_to_a_task() {
    let task = Ulid::generate();
    let lower = task.to_string().to_ascii_lowercase();
    assert_eq!(super::owned(&format!("t_{lower}-1")), None);
    assert_eq!(super::owned(&format!("t_{lower}-0000")), None);
    for file in [format!("t_{lower}-0001"), format!("T_{task}-0001")] {
        assert_eq!(super::owned(&file), Some((task, id_at(task, 1))), "{file}");
    }
}

#[test]
fn a_task_s_description_and_steps_open_its_document() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    applied(
        &mut state,
        Op::TaskDescribe {
            id: task,
            d: crate::event::Body {
                body: Some("Call the vet first.".into()),
            },
        },
    );
    for (step, text, order) in [
        (Ulid::generate(), "book", "b"),
        (Ulid::generate(), "pay", "a"),
    ] {
        applied(
            &mut state,
            Op::StepAdd {
                id: task,
                d: crate::event::StepAdd {
                    step,
                    text: text.into(),
                    order: order.into(),
                },
            },
        );
    }
    let paid = state.tasks[&task]
        .steps
        .iter()
        .find(|one| one.text == "pay")
        .unwrap()
        .id;
    applied(
        &mut state,
        Op::StepDone {
            id: task,
            d: crate::event::StepRef { step: paid },
        },
    );

    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, first);

    let body = crate::docs::read(room.path(), &file_at(task, 1)).unwrap();
    assert_eq!(
        body,
        format!(
            "{}\nCall the vet first.\n\n- [x] pay\n- [ ] book\n",
            seed(task)
        )
    );
    assert!(crate::stages::reconciled(&state.tasks[&task], None, &body).is_empty());
}

#[test]
fn a_task_erased_for_good_takes_its_document_along() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, first);
    let doc = of(&state, task).unwrap().id;

    assert_eq!(
        super::erased_with(&state, task),
        vec![Op::DocDelete { id: doc }, Op::TaskDelete { id: task }]
    );
    let alone = Ulid::generate();
    assert_eq!(
        super::erased_with(&state, alone),
        vec![Op::TaskDelete { id: alone }]
    );
}

#[test]
fn a_story_that_kept_its_task_keeps_its_words_through_an_erase_from_elsewhere() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, first);
    let erase = super::erased_with(&state, task);
    applied(
        &mut state,
        Op::TaskUpdate {
            id: task,
            d: crate::event::TaskPatch {
                read_as: Some(Some(crate::Reading::Story)),
                ..Default::default()
            },
        },
    );

    for op in erase {
        applied(&mut state, op);
    }

    assert!(state.tasks.contains_key(&task));
    assert!(of(&state, task).is_some(), "the story lost its words");
}

#[test]
fn words_that_reach_a_task_already_erased_go_with_it() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, Op::TaskDelete { id: task });

    applied(&mut state, words);

    assert!(state.docs.values().all(|one| one.task_of != Some(task)));
    assert!(state.is_erased(id_at(task, 1)));
}

#[test]
fn a_task_erased_without_naming_its_words_still_takes_them() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);

    applied(&mut state, Op::TaskDelete { id: task });

    assert!(of(&state, task).is_none());
    assert!(state.is_erased(id_at(task, 1)));
}

#[test]
fn every_turn_of_a_routine_answers_to_its_first() {
    let mut state = State::default();
    let first = Ulid::generate();
    let second = Ulid::generate();
    let third = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: first,
            d: TaskAdd::new("Water the plants", "a0"),
        },
    );
    for (id, before) in [(second, first), (third, second)] {
        let mut d = TaskAdd::new("Water the plants", "a1");
        d.after = Some(before);
        applied(&mut state, Op::TaskAdd { id, d });
    }

    assert_eq!(super::owner(&state, third), first);
    assert_eq!(super::owner(&state, second), first);
    assert_eq!(super::owner(&state, first), first);
    let alone = Ulid::generate();
    assert_eq!(super::owner(&state, alone), alone);
}

#[test]
fn a_routine_s_words_are_found_on_the_turn_still_open() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let first = Ulid::generate();
    let second = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: first,
            d: TaskAdd::new("Water the plants", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        first,
        first,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    applied(
        &mut state,
        Op::TaskDone {
            id: first,
            filled: false,
        },
    );
    let mut d = TaskAdd::new("Water the plants", "a1");
    d.after = Some(first);
    applied(&mut state, Op::TaskAdd { id: second, d });

    assert_eq!(super::behind(&state).get(&file_at(first, 1)), Some(&second));
}

#[test]
fn a_task_s_document_opens_with_its_template_then_its_own_words() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Ship 4.2", "a0"),
        },
    );
    applied(
        &mut state,
        Op::TaskDescribe {
            id: task,
            d: crate::event::Body {
                body: Some("Friday, after lunch.".into()),
            },
        },
    );

    let first = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "## Steps\r\n\r\n- [ ] Back up first\r\n",
        None,
    )
    .unwrap();
    applied(&mut state, first);

    let body = crate::docs::read(room.path(), &file_at(task, 1)).unwrap();
    assert_eq!(
        body,
        format!(
            "{}\n## Steps\n\n- [ ] Back up first\n\nFriday, after lunch.\n",
            seed(task)
        )
    );
    let ops = crate::stages::reconciled(&state.tasks[&task], None, &body);
    assert!(
        matches!(&ops[..], [Op::StepAdd { d, .. }] if d.text == "Back up first"),
        "{ops:?}"
    );
}

#[test]
fn a_step_the_template_already_lists_is_not_written_twice() {
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Ship 4.2", "a0"),
        },
    );
    applied(
        &mut state,
        Op::StepAdd {
            id: task,
            d: crate::event::StepAdd {
                step: Ulid::generate(),
                text: "Back up first".into(),
                order: "a0".into(),
            },
        },
    );

    let body = super::opened(&state, task, "## Steps\n\n- [ ] Back up first\n");

    assert_eq!(body.matches("Back up first").count(), 1, "{body}");
}

#[test]
fn a_task_s_words_go_into_the_template_s_sections_not_after_them() {
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Ship 4.2", "a0"),
        },
    );
    applied(
        &mut state,
        Op::TaskDescribe {
            id: task,
            d: crate::event::Body {
                body: Some("Friday.".into()),
            },
        },
    );
    applied(
        &mut state,
        Op::StepAdd {
            id: task,
            d: crate::event::StepAdd {
                step: Ulid::generate(),
                text: "Back up".into(),
                order: "a0".into(),
            },
        },
    );
    let template = "## Description\n<!-- What for. -->\n\n## Steps\n<!-- - [ ] The first step -->\n\n## Notes\n<!-- Anything. -->\n";

    let body = super::opened(&state, task, template);

    assert_eq!(
        body,
        format!(
            "{}\n## Description\n<!-- What for. -->\n\nFriday.\n\n## Steps\n<!-- - [ ] The first step -->\n\n- [ ] Back up\n\n## Notes\n<!-- Anything. -->\n",
            seed(task)
        )
    );
}

#[test]
fn a_description_fills_the_section_the_template_keeps_for_it() {
    let body = "---\ntask: x\n---\n\n## Description\n<!-- What and why -->\n\nOld words.\n\n## Steps\n<!-- - [ ] The first step -->\n";
    assert_eq!(
        super::described(body, "New words.\n"),
        "---\ntask: x\n---\n\n## Description\n<!-- What and why -->\n\nNew words.\n\n## Steps\n<!-- - [ ] The first step -->\n"
    );
    assert_eq!(
        super::described("---\ntask: x\n---\n\nNotes.\n", "Said."),
        "---\ntask: x\n---\n\nNotes.\n\nSaid.\n"
    );
}

#[test]
fn a_new_description_takes_the_old_one_s_own_headings_with_it() {
    let body = "## Description\n<!-- What and why -->\n";
    let once = super::described(
        body,
        "Intro\n# Context\nold detail\n```\n# not a heading\n```\n",
    );

    let twice = super::described(&format!("{once}\n## Steps\n"), "New text");

    assert_eq!(
        twice,
        "## Description\n<!-- What and why -->\n\nNew text\n\n## Steps\n"
    );
}

#[test]
fn a_routine_s_later_turn_still_reaches_its_page_once_the_first_is_erased() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let first = Ulid::generate();
    let second = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: first,
            d: TaskAdd::new("Water the plants", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        first,
        first,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    let mut d = TaskAdd::new("Water the plants", "a1");
    d.after = Some(first);
    applied(&mut state, Op::TaskAdd { id: second, d });

    applied(&mut state, Op::TaskDelete { id: first });

    assert_eq!(super::owner(&state, second), first);
    assert!(of(&state, super::owner(&state, second)).is_some());
}

#[test]
fn a_routine_s_page_goes_with_its_last_turn_once_the_first_is_erased() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let first = Ulid::generate();
    let second = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: first,
            d: TaskAdd::new("Water the plants", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        first,
        first,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    let mut d = TaskAdd::new("Water the plants", "a1");
    d.after = Some(first);
    applied(&mut state, Op::TaskAdd { id: second, d });
    applied(&mut state, Op::TaskDelete { id: first });

    applied(&mut state, Op::TaskDelete { id: second });

    assert!(of(&state, first).is_none());
    assert!(state.is_erased(id_at(first, 1)));
}

#[test]
fn a_task_s_journal_stays_in_its_history_and_off_a_page_made_for_it() {
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Rina's booster", "a0"),
        },
    );
    applied(
        &mut state,
        Op::TaskLog {
            id: task,
            d: crate::event::LogAdd::new(Ulid::generate(), "Called the vet.\n- [ ] not a step"),
        },
    );
    let template =
        "## Description\n<!-- What has to happen -->\n\n## Notes\n<!-- What you find out -->\n";

    let page = super::opened(&state, task, template);

    assert!(!page.contains("Called the vet."), "{page}");
    assert!(
        page.ends_with("## Notes\n<!-- What you find out -->\n"),
        "{page}"
    );
    assert!(crate::stages::stages(&page).is_empty(), "{page}");
}

#[test]
fn a_routine_s_journal_stays_off_its_page_since_its_close_logs_this_time_again() {
    let mut state = State::default();
    let task = Ulid::generate();
    let mut round = TaskAdd::new("Water the plants", "a0");
    round.repeat = Some(crate::model::Repeat::due(crate::model::Cadence {
        every: 1,
        unit: crate::model::Unit::Week,
    }));
    applied(&mut state, Op::TaskAdd { id: task, d: round });
    applied(
        &mut state,
        Op::TaskLog {
            id: task,
            d: crate::event::LogAdd::new(Ulid::generate(), "The fern looked dry."),
        },
    );

    let page = super::opened(
        &state,
        task,
        "## Every round\n<!-- - [ ] What to do -->\n\n## This time\n<!-- Anything different? -->\n",
    );
    assert!(!page.contains("The fern looked dry."), "{page}");
    assert!(crate::closing::said_in(&page, &crate::closing::THIS_TIME).is_empty());
}

#[test]
fn another_machine_s_version_of_a_page_stays_on_it_under_its_own_heading() {
    let task = Ulid::generate();
    let mine = format!("{}\n## Notes\nMine.\n", seed(task));
    let theirs = format!("{}\n## Notes\nTheirs.\n- [ ] a box of theirs\n", seed(task));

    let kept = super::kept_beside(&mine, &theirs, "Other version");

    assert!(kept.starts_with(mine.trim_end()), "{kept}");
    assert!(
        kept.contains("## Other version\n\n### Notes\nTheirs."),
        "{kept}"
    );
    assert_eq!(kept.matches("task:").count(), 1, "{kept}");
    assert_eq!(crate::stages::stages(&kept).len(), 0, "{kept}");
    assert_eq!(super::kept_beside(&kept, &theirs, "Other version"), kept);
}

#[test]
fn keeping_another_version_beside_a_page_adds_no_step_and_ticks_none() {
    let task = Ulid::generate();
    let mine = format!("{}\n## Every round\n- [ ] water\n- [x] feed\n", seed(task));
    let theirs = format!(
        "{}\n## Every round\n- [ ] water\n- [x] feed\n* [ ] starred\n+ [X] plus\n1. [ ] numbered\n2) [x] parens\n  - [ ] indented\n\t- [ ] tabbed\n> - [ ] quoted\n",
        seed(task)
    );

    let kept = super::kept_beside(&mine, &theirs, "Other version");

    assert_ne!(kept, mine, "{kept}");
    let said = |body: &str| -> Vec<(String, bool)> {
        crate::stages::stages(body)
            .into_iter()
            .map(|one| (one.text, one.done))
            .collect()
    };
    assert_eq!(said(&kept), said(&mine), "{kept}");
}

#[test]
fn a_description_s_own_headings_sit_one_level_under_its_section() {
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Audit", "a0"),
        },
    );
    applied(
        &mut state,
        Op::TaskDescribe {
            id: task,
            d: crate::event::Body {
                body: Some("## Scope\nAll of it.\n```\n## code\n```".into()),
            },
        },
    );

    let page = super::opened(&state, task, "## Description\n<!-- what -->\n");
    assert!(page.contains("### Scope\nAll of it."), "{page}");
    assert!(page.contains("```\n## code\n```"), "{page}");
}

#[test]
fn a_box_in_old_words_stays_text_but_a_link_in_a_bullet_is_left_alone() {
    assert_eq!(super::unboxed("1. [ ] buy food"), r"1. \[ ] buy food");
    assert_eq!(super::unboxed("> - [x] ask"), r"> - \[x] ask");
    assert_eq!(super::unboxed("- [docs](https://x)"), "- [docs](https://x)");
}

#[test]
fn a_task_s_words_are_put_away_while_no_turn_of_it_is_open() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let first = Ulid::generate();
    let second = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: first,
            d: TaskAdd::new("Water the plants", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        first,
        first,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    let away = |state: &State| state.held_away(of(state, first).unwrap());
    assert!(!away(&state));

    applied(
        &mut state,
        Op::TaskDone {
            id: first,
            filled: false,
        },
    );
    assert!(away(&state));

    let mut d = TaskAdd::new("Water the plants", "a1");
    d.after = Some(first);
    applied(&mut state, Op::TaskAdd { id: second, d });
    assert!(
        !away(&state),
        "the open turn writes on the first one's words"
    );

    applied(
        &mut state,
        Op::TaskDone {
            id: second,
            filled: false,
        },
    );
    assert!(away(&state));
    applied(&mut state, Op::TaskReopen { id: second });
    assert!(!away(&state));
}

#[test]
fn a_page_hung_under_a_hidden_task_s_page_goes_out_of_sight_with_it() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Surprise for Ana", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    let up = of(&state, task).expect("the task's document").clone();
    let mut page = up.clone();
    page.id = Ulid::generate();
    page.file = "hoja0001-0001".into();
    page.task_of = None;
    page.page_of = Some(up.id);
    state.docs.insert(page.id, page.clone());

    assert!(state.doc_in_sight(&page));
    state.tasks.get_mut(&task).unwrap().hidden = true;
    assert!(!state.doc_in_sight(&up));
    assert!(!state.doc_in_sight(&page), "its page told of a hidden task");
}

#[test]
fn what_an_agent_sees_leaves_out_a_page_hung_under_a_hidden_task_s_page() {
    let room = tempfile::tempdir().unwrap();
    let mut state = State::default();
    let task = Ulid::generate();
    applied(
        &mut state,
        Op::TaskAdd {
            id: task,
            d: TaskAdd::new("Surprise for Ana", "a0"),
        },
    );
    let words = made(
        room.path(),
        &crate::history::Writer::now(room.path(), None),
        &state,
        task,
        task,
        "",
        None,
    )
    .unwrap();
    applied(&mut state, words);
    let up = of(&state, task).expect("the task's document").clone();
    let mut page = up.clone();
    page.id = Ulid::generate();
    page.file = "hoja0001-0001".into();
    page.task_of = None;
    page.page_of = Some(up.id);
    state.docs.insert(page.id, page.clone());

    let mut seen = state.clone();
    seen.hung_out_of_sight();
    assert_eq!(seen.docs.len(), 2, "a page of a task in sight stays");

    state.tasks.get_mut(&task).unwrap().hidden = true;
    state.hung_out_of_sight();
    assert!(
        state.docs.contains_key(&up.id),
        "a task's own page stays for its task"
    );
    assert!(!state.docs.contains_key(&page.id));
}

fn page_for(routine: bool, lang: &str) -> &'static str {
    let mut task = crate::model::Task::new(Ulid::generate(), "x", "a0");
    if routine {
        task.after = Some(Ulid::generate());
    }
    super::template(&task, Some(lang))
}

#[test]
fn a_task_opens_on_the_same_page_in_english_as_before_the_texts_moved_to_files() {
    assert_eq!(
        page_for(false, "en"),
        "## Description\n<!-- What has to happen, and why? A line or two is enough. -->\n\n## Done when\n<!-- How you will know it is finished. -->\n\n## Steps\n<!-- - [ ] The first step -->\n\n## Notes\n<!-- What you find out along the way. -->\n\n## When it closes\n<!-- What worked? What would you do differently next time? -->\n"
    );
}

#[test]
fn a_task_opens_on_the_same_page_in_spanish_as_before_the_texts_moved_to_files() {
    assert_eq!(
        page_for(false, "es"),
        "## Descripción\n<!-- ¿Qué hay que lograr y por qué? Una o dos líneas bastan. -->\n\n## Para estar lista\n<!-- Cómo vas a saber que está hecha. -->\n\n## Pasos\n<!-- - [ ] El primer paso -->\n\n## Notas\n<!-- Lo que vayas averiguando mientras la haces. -->\n\n## Al cerrarla\n<!-- ¿Qué funcionó? ¿Qué harías distinto la próxima vez? -->\n"
    );
}

#[test]
fn a_routine_opens_on_the_same_page_in_english_as_before_the_texts_moved_to_files() {
    assert_eq!(
        page_for(true, "en"),
        "## What for\n<!-- Why this comes back, in a line. -->\n\n## Every round\n<!-- - [ ] What to do each round -->\n\n## This time\n<!-- Anything different this round? -->\n"
    );
}

#[test]
fn a_routine_opens_on_the_same_page_in_spanish_as_before_the_texts_moved_to_files() {
    assert_eq!(
        page_for(true, "es"),
        "## Para qué\n<!-- Por qué vuelve, en una línea. -->\n\n## Cada vuelta\n<!-- - [ ] Lo que hay que hacer cada vez -->\n\n## Esta vez\n<!-- ¿Algo distinto en esta vuelta? -->\n"
    );
}

#[test]
fn a_language_with_no_page_opens_on_the_english_one() {
    assert_eq!(page_for(false, "fr"), page_for(false, "en"));
    assert_eq!(page_for(true, "pt-BR"), page_for(true, "en"));
}

// A document that names the task it goes with, and what closing, reopening or deleting that task does to it.
mod with_task {
    use super::*;
    use crate::event::{DocAdd, FolderAdd, Said};
    use crate::model::{DocId, FolderId};
    use crate::view::Scope;

    fn at(ms: i64) -> jiff::Timestamp {
        jiff::Timestamp::from_millisecond(ms).unwrap()
    }

    fn tell(state: &mut State, ms: i64, device: &str, op: Op) {
        state.apply(&Event::new(DeviceId(device.into()), at(ms), op));
    }

    fn task(state: &mut State, ms: i64, title: &str) -> Ulid {
        let id = Ulid::generate();
        tell(
            state,
            ms,
            "dev_a",
            Op::TaskAdd {
                id,
                d: TaskAdd::new(title, "a0"),
            },
        );
        id
    }

    fn body(mother: Ulid) -> String {
        format!("---\nwith_task: {mother}\n---\n# Plan\n\nWords.\n")
    }

    fn add(
        state: &mut State,
        ms: i64,
        device: &str,
        mother: Option<Ulid>,
        file: &str,
        folder: Option<FolderId>,
        page_of: Option<DocId>,
    ) -> DocId {
        let id = Ulid::generate();
        let text = match mother {
            Some(mother) => body(mother),
            None => "# Plan\n\nWords.\n".to_string(),
        };
        tell(
            state,
            ms,
            device,
            Op::DocAdd {
                id,
                d: DocAdd {
                    file: file.into(),
                    order: "a0".into(),
                    made: None,
                    wrote: None,
                    by: None,
                    guest: false,
                    sown: false,
                    said: Some(Said::of(&text)),
                    folder,
                    page_of,
                    task_of: None,
                    edited: None,
                },
            },
        );
        id
    }

    fn join_agent(state: &mut State) {
        tell(
            state,
            0,
            "dev_agent",
            Op::DeviceJoin {
                d: DeviceId("dev_agent".into()),
                k: Some(crate::event::DeviceKind::Agent),
                p: None,
            },
        );
    }

    fn away(state: &State, id: DocId) -> bool {
        state.held_away(&state.docs[&id])
    }

    fn done(state: &mut State, ms: i64, id: Ulid) {
        tell(state, ms, "dev_a", Op::TaskDone { id, filled: false });
    }

    #[test]
    fn closing_the_mother_puts_the_document_away_and_reopening_it_brings_it_back() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        assert!(!away(&state, doc));
        assert_eq!(state.docs[&doc].with_task, Some(mother));

        done(&mut state, 3, mother);
        assert!(away(&state, doc));
        assert!(
            !state.docs[&doc].archived,
            "the task holds it, not a mark of its own"
        );
        assert!(state.gone_with_its_mother(&state.docs[&doc]));

        tell(&mut state, 4, "dev_a", Op::TaskReopen { id: mother });
        assert!(!away(&state, doc));

        tell(&mut state, 5, "dev_a", Op::TaskDrop { id: mother });
        assert!(away(&state, doc), "dropping closes it as well");
    }

    #[test]
    fn a_document_naming_no_task_is_never_put_away_by_one() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", None, "d-0001", None, None);
        done(&mut state, 3, mother);
        assert!(!away(&state, doc));
    }

    #[test]
    fn the_archive_and_the_library_each_hold_what_the_scope_asks_for() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let with = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        let free = add(&mut state, 2, "dev_a", None, "d-0002", None, None);
        let kept_by = |state: &State, scope, id: DocId| state.doc_kept_by(scope, &state.docs[&id]);

        assert!(kept_by(&state, Scope::Open, with));
        assert!(!kept_by(&state, Scope::Archived, with));

        done(&mut state, 3, mother);
        assert!(!kept_by(&state, Scope::Open, with));
        assert!(kept_by(&state, Scope::Archived, with));
        assert!(kept_by(&state, Scope::Either, with));
        assert!(kept_by(&state, Scope::Open, free));
        assert!(!kept_by(&state, Scope::Archived, free));
    }

    #[test]
    fn a_routine_takes_the_document_once_no_turn_is_open_and_the_latest_closing_decides() {
        let mut state = State::default();
        let first = task(&mut state, 1, "Water the plants");
        let doc = add(&mut state, 2, "dev_a", Some(first), "d-0001", None, None);
        done(&mut state, 3, first);
        assert!(away(&state, doc));

        let second = Ulid::generate();
        let mut turn = TaskAdd::new("Water the plants", "a1");
        turn.after = Some(first);
        tell(
            &mut state,
            4,
            "dev_a",
            Op::TaskAdd {
                id: second,
                d: turn,
            },
        );
        assert!(!away(&state, doc), "a turn is open again");

        done(&mut state, 5, second);
        assert!(away(&state, doc));

        // Written after the first closing but before the last one: the last one counts.
        let late = add(&mut state, 4, "dev_a", Some(first), "d-0002", None, None);
        assert!(
            away(&state, late),
            "the routine's latest closing is after its line"
        );

        tell(&mut state, 6, "dev_a", Op::TaskReopen { id: second });
        assert!(!away(&state, doc));
    }

    #[test]
    fn naming_a_task_that_is_a_part_of_another_goes_nowhere() {
        let mut state = State::default();
        let parent = task(&mut state, 1, "Move house");
        let part = Ulid::generate();
        let mut d = TaskAdd::new("Pack the books", "a0");
        d.part_of = Some(parent);
        tell(&mut state, 2, "dev_a", Op::TaskAdd { id: part, d });
        let doc = add(&mut state, 3, "dev_a", Some(part), "d-0001", None, None);

        done(&mut state, 4, part);
        assert!(!away(&state, doc), "only a task of its own is a mother");
    }

    #[test]
    fn deleting_the_mother_leaves_what_it_had_put_away_in_the_archive() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        done(&mut state, 3, mother);

        tell(&mut state, 4, "dev_a", Op::TaskDelete { id: mother });
        assert!(
            state.docs[&doc].archived,
            "the mother is gone and will never reopen"
        );
        assert!(away(&state, doc));
        assert!(!state.mother_stands(&state.docs[&doc]));
        assert!(!state.gone_with_its_mother(&state.docs[&doc]));
    }

    #[test]
    fn deleting_a_mother_that_is_still_open_leaves_the_document_in_the_library() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);

        tell(&mut state, 3, "dev_a", Op::TaskDelete { id: mother });
        assert!(!state.docs[&doc].archived);
        assert!(!away(&state, doc));
    }

    #[test]
    fn deleting_one_turn_of_a_closed_routine_keeps_the_document_with_what_is_left() {
        let mut state = State::default();
        let first = task(&mut state, 1, "Water the plants");
        let doc = add(&mut state, 2, "dev_a", Some(first), "d-0001", None, None);
        done(&mut state, 3, first);
        let second = Ulid::generate();
        let mut turn = TaskAdd::new("Water the plants", "a1");
        turn.after = Some(first);
        tell(
            &mut state,
            4,
            "dev_a",
            Op::TaskAdd {
                id: second,
                d: turn,
            },
        );
        done(&mut state, 5, second);

        tell(&mut state, 6, "dev_a", Op::TaskDelete { id: second });
        assert!(
            state.mother_stands(&state.docs[&doc]),
            "its first turn is still here"
        );
        assert!(!state.docs[&doc].archived);
        assert!(away(&state, doc));
    }

    #[test]
    fn an_agent_naming_a_mother_already_closed_waits_for_the_persons_word() {
        let mut state = State::default();
        join_agent(&mut state);
        let mother = task(&mut state, 1, "Plan the trip");
        done(&mut state, 3, mother);

        let doc = add(
            &mut state,
            5,
            "dev_agent",
            Some(mother),
            "dev_agent-0001",
            None,
            None,
        );
        assert!(
            !away(&state, doc),
            "a line written after the closing hides nothing by itself"
        );

        // An agent cannot give that word either.
        let said = Said::of(&body(mother)).with_task_agreed();
        tell(
            &mut state,
            6,
            "dev_agent",
            Op::DocSaid {
                id: doc,
                d: said.clone(),
            },
        );
        assert!(!away(&state, doc));
        assert_eq!(state.docs[&doc].with_task_agreed, None);

        tell(&mut state, 7, "dev_a", Op::DocSaid { id: doc, d: said });
        assert!(away(&state, doc), "the person confirmed it");
        assert_eq!(state.docs[&doc].with_task_agreed, Some(mother));

        // The word goes with the value: an agent putting the line back later does not inherit it.
        let other = task(&mut state, 8, "Another trip");
        done(&mut state, 9, other);
        tell(
            &mut state,
            10,
            "dev_agent",
            Op::DocSaid {
                id: doc,
                d: Said::of(&body(other)),
            },
        );
        assert!(!away(&state, doc));
        assert_eq!(state.docs[&doc].with_task_agreed, None);
        tell(
            &mut state,
            11,
            "dev_agent",
            Op::DocSaid {
                id: doc,
                d: Said::of(&body(mother)),
            },
        );
        assert!(
            !away(&state, doc),
            "the old word does not come back with the old value"
        );

        // The next closing of the mother does take it.
        tell(&mut state, 12, "dev_a", Op::TaskReopen { id: mother });
        done(&mut state, 13, mother);
        assert!(away(&state, doc));
    }

    #[test]
    fn reading_the_same_line_again_does_not_move_its_stamp() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        done(&mut state, 3, mother);

        tell(
            &mut state,
            9,
            "dev_agent",
            Op::DocSaid {
                id: doc,
                d: Said::of(&body(mother)),
            },
        );
        assert_eq!(state.docs[&doc].with_task_at, Some(at(2)));
        assert!(
            away(&state, doc),
            "an agent saving the body again changes nothing"
        );
    }

    #[test]
    fn removing_the_line_lets_the_document_go_back_to_the_library() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        done(&mut state, 3, mother);
        assert!(away(&state, doc));

        tell(
            &mut state,
            4,
            "dev_a",
            Op::DocSaid {
                id: doc,
                d: Said::of("# Plan\n\nWords.\n"),
            },
        );
        assert_eq!(state.docs[&doc].with_task, None);
        assert!(!away(&state, doc));
    }

    #[test]
    fn a_page_follows_the_document_it_hangs_from() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        let page = add(&mut state, 2, "dev_a", None, "d-0002", None, Some(doc));
        assert!(!away(&state, page));

        done(&mut state, 3, mother);
        assert!(away(&state, page));
        assert!(state.held_by_another(&state.docs[&page]));

        tell(&mut state, 4, "dev_a", Op::TaskReopen { id: mother });
        assert!(!away(&state, page));
    }

    #[test]
    fn deleting_the_folder_of_a_document_put_away_keeps_where_it_was_and_not_the_archive() {
        let mut state = State::default();
        let folder = Ulid::generate();
        tell(
            &mut state,
            1,
            "dev_a",
            Op::FolderAdd {
                id: folder,
                d: FolderAdd {
                    name: "Trips".into(),
                    order: "a0".into(),
                    parent: None,
                    icon: None,
                    color: None,
                    computer: None,
                },
            },
        );
        let mother = task(&mut state, 2, "Plan the trip");
        let doc = add(
            &mut state,
            3,
            "dev_a",
            Some(mother),
            "d-0001",
            Some(folder),
            None,
        );
        done(&mut state, 4, mother);

        tell(&mut state, 5, "dev_a", Op::FolderDelete { id: folder });
        let kept = &state.docs[&doc];
        assert_eq!(kept.folder, None);
        assert!(kept.folder_was.is_some(), "it remembers the folder it left");
        assert!(!kept.archived, "only its task holds it");
        assert!(away(&state, doc));

        tell(&mut state, 6, "dev_a", Op::TaskReopen { id: mother });
        assert!(
            !away(&state, doc),
            "reopening brings it back to the library"
        );
        assert!(state.docs[&doc].folder_was.is_some());
    }

    #[test]
    fn two_machines_applying_the_events_in_another_order_end_alike() {
        let mother = Ulid::generate();
        let doc = Ulid::generate();
        let text = body(mother);
        let events = [
            Event::new(
                DeviceId("dev_a".into()),
                at(1),
                Op::TaskAdd {
                    id: mother,
                    d: TaskAdd::new("Plan the trip", "a0"),
                },
            ),
            Event::new(
                DeviceId("dev_a".into()),
                at(2),
                Op::DocAdd {
                    id: doc,
                    d: DocAdd {
                        file: "d-0001".into(),
                        order: "a0".into(),
                        made: None,
                        wrote: None,
                        by: None,
                        guest: false,
                        sown: false,
                        said: Some(Said::of(&text)),
                        folder: None,
                        page_of: None,
                        task_of: None,
                        edited: None,
                    },
                },
            ),
            Event::new(
                DeviceId("dev_b".into()),
                at(3),
                Op::TaskDone {
                    id: mother,
                    filled: false,
                },
            ),
        ];
        // The task is always added before it is closed; the document can arrive at any point.
        let orders: [[usize; 3]; 3] = [[0, 1, 2], [0, 2, 1], [1, 0, 2]];
        let settled: Vec<_> = orders
            .iter()
            .map(|order| {
                let mut state = State::default();
                for at in order {
                    state.apply(&events[*at]);
                }
                let kept = &state.docs[&doc];
                (
                    kept.with_task,
                    kept.with_task_at,
                    state.held_away(kept),
                    state.gone_with_its_mother(kept),
                )
            })
            .collect();
        assert_eq!(settled[0].0, Some(mother));
        assert!(settled[0].2, "closed after the line was written");
        for one in &settled {
            assert_eq!(one, &settled[0]);
        }
    }

    #[test]
    fn an_event_from_a_build_that_never_read_the_line_changes_nothing_of_it() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        done(&mut state, 3, mother);

        let mut old = serde_json::to_value(Said::of("# Plan\n\nWords, edited.\n")).unwrap();
        old.as_object_mut().unwrap().remove("with_task");
        old.as_object_mut().unwrap().remove("with_task_agreed");
        let said: Said = serde_json::from_value(old).unwrap();
        assert_eq!(said.with_task, None, "absent is not the same as null");
        assert!(!said.with_task_agreed);

        tell(&mut state, 4, "dev_old", Op::DocSaid { id: doc, d: said });
        assert_eq!(state.docs[&doc].with_task, Some(mother));
        assert!(away(&state, doc));
    }

    #[test]
    fn a_said_that_names_a_task_says_so_and_one_that_names_none_clears_it() {
        let mother = Ulid::generate();
        let named = serde_json::to_value(Said::of(&body(mother))).unwrap();
        assert_eq!(named["with_task"], serde_json::json!(mother.to_string()));
        let none = serde_json::to_value(Said::of("# Plan\n")).unwrap();
        assert!(none["with_task"].is_null());
        assert!(none.as_object().unwrap().contains_key("with_task"));
    }

    #[test]
    fn the_line_naming_the_mother_is_bookkeeping_and_never_what_a_search_found() {
        assert!(super::super::bookkept("task: 01M563T6T541A3Q2PP5YQW5XK1"));
        assert!(super::super::bookkept(
            "with_task: 01M563T6T541A3Q2PP5YQW5XK1"
        ));
        assert!(super::super::bookkept(
            "  With_Task : 01M563T6T541A3Q2PP5YQW5XK1"
        ));
        assert!(!super::super::bookkept("tasks: pack"));
        assert!(!super::super::bookkept("with_tasks: pack"));
        assert!(!super::super::bookkept("title: with_task: a"));
        assert!(!super::super::bookkept("with task"));
    }

    #[test]
    fn going_back_to_a_version_keeps_the_line_the_document_has_now() {
        let mother = Ulid::generate();
        let other = Ulid::generate();
        let with = body(mother);
        let plain = "# Plan\n\nWords.\n";

        assert_eq!(
            super::super::with_task_kept(plain, &with),
            plain.to_string()
        );
        let added = super::super::with_task_kept(&with, plain);
        assert_eq!(super::super::with_task_in(&added), Some(mother));
        let swapped = super::super::with_task_kept(&body(other), &with);
        assert_eq!(super::super::with_task_in(&swapped), Some(other));
        assert_eq!(super::super::with_task_kept(&with, &with), with);
    }

    fn turn_of(state: &mut State, ms: i64, first: Ulid) -> Ulid {
        let id = Ulid::from_parts(4_000_000_000_000 + ms as u64, 1);
        let mut turn = TaskAdd::new("Water the plants", "a1");
        turn.after = Some(first);
        tell(state, ms, "dev_a", Op::TaskAdd { id, d: turn });
        id
    }

    fn tongue(state: &mut State, ms: i64, id: DocId, of: DocId) {
        tell(
            state,
            ms,
            "dev_a",
            Op::DocTongue {
                id,
                d: crate::event::Tongue { of: Some(of) },
            },
        );
    }

    #[test]
    fn its_mother_is_the_open_turn_else_the_latest_and_says_which() {
        let mut state = State::default();
        let first = task(&mut state, 1, "Water the plants");
        let doc = add(&mut state, 2, "dev_a", Some(first), "d-0001", None, None);
        let kept = |state: &State| state.docs[&doc].clone();

        let (shown, open) = state.its_mother(&kept(&state)).unwrap();
        assert_eq!((shown.id, open), (first, true));

        done(&mut state, 3, first);
        let (shown, open) = state.its_mother(&kept(&state)).unwrap();
        assert_eq!((shown.id, open), (first, false));

        let second = turn_of(&mut state, 4, first);
        let (shown, open) = state.its_mother(&kept(&state)).unwrap();
        assert_eq!((shown.id, open), (second, true));

        let third = turn_of(&mut state, 5, second);
        done(&mut state, 6, second);
        done(&mut state, 7, third);
        let (shown, open) = state.its_mother(&kept(&state)).unwrap();
        assert_eq!(
            (shown.id, open),
            (third, false),
            "the latest turn when none is open"
        );

        tell(&mut state, 8, "dev_a", Op::TaskReopen { id: first });
        let (shown, open) = state.its_mother(&kept(&state)).unwrap();
        assert_eq!(
            (shown.id, open),
            (first, true),
            "an open turn beats a later one"
        );
    }

    #[test]
    fn a_document_naming_no_task_or_a_part_has_no_mother() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let free = add(&mut state, 2, "dev_a", None, "d-0001", None, None);
        assert!(state.its_mother(&state.docs[&free]).is_none());

        let with = add(&mut state, 3, "dev_a", Some(mother), "d-0002", None, None);
        let page = add(
            &mut state,
            4,
            "dev_a",
            Some(mother),
            "d-0003",
            None,
            Some(with),
        );
        assert!(state.its_mother(&state.docs[&page]).is_none());
        assert!(state.its_mother(&state.docs[&with]).is_some());
    }

    #[test]
    fn going_with_lists_the_anchors_once_in_the_order_they_were_made() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let other = task(&mut state, 1, "Cook");
        let late = add(&mut state, 9, "dev_a", Some(mother), "d-0003", None, None);
        let early = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        let spanish = add(&mut state, 3, "dev_a", Some(mother), "d-0002", None, None);
        tongue(&mut state, 4, spanish, early);
        add(&mut state, 5, "dev_a", Some(other), "d-0004", None, None);
        add(&mut state, 6, "dev_a", None, "d-0005", None, None);

        let files: Vec<_> = state
            .going_with(mother)
            .iter()
            .map(|kept| kept.file.clone())
            .collect();
        assert_eq!(files, ["d-0001", "d-0003"]);
        assert_eq!(state.going_with(mother)[1].id, late);
        assert!(state.going_with(Ulid::generate()).is_empty());
    }

    #[test]
    fn every_turn_of_a_routine_lists_the_same_documents() {
        let mut state = State::default();
        let first = task(&mut state, 1, "Water the plants");
        let doc = add(&mut state, 2, "dev_a", Some(first), "d-0001", None, None);
        let second = turn_of(&mut state, 3, first);
        let other = add(&mut state, 4, "dev_a", Some(second), "d-0002", None, None);

        for turn in [first, second] {
            let ids: Vec<_> = state.going_with(turn).iter().map(|kept| kept.id).collect();
            assert_eq!(ids, [doc, other]);
        }
    }

    #[test]
    fn only_a_plain_document_or_its_translation_can_name_a_mother() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let plain = add(&mut state, 2, "dev_a", None, "d-0001", None, None);
        let other = add(&mut state, 3, "dev_a", None, "d-0002", None, None);
        tongue(&mut state, 4, other, plain);
        let page = add(&mut state, 5, "dev_a", None, "d-0003", None, Some(plain));
        let words = add(&mut state, 6, "dev_a", None, "d-0004", None, None);
        state.docs.get_mut(&words).unwrap().task_of = Some(mother);

        assert!(state.names_its_mother(&state.docs[&plain]));
        assert!(state.names_its_mother(&state.docs[&other]));
        assert!(!state.names_its_mother(&state.docs[&page]));
        assert!(!state.names_its_mother(&state.docs[&words]));
    }

    fn through_the_wire(said: &Said) -> serde_json::Value {
        serde_json::to_value(said).unwrap()
    }

    fn said_from(value: serde_json::Value) -> Said {
        let event = Event::new(
            DeviceId("dev_old".into()),
            at(10),
            Op::DocSaid {
                id: Ulid::generate(),
                d: serde_json::from_value(value).unwrap(),
            },
        );
        let line = serde_json::to_string(&event).unwrap();
        match serde_json::from_str::<Event>(&line).unwrap().op {
            Op::DocSaid { d, .. } => d,
            _ => unreachable!(),
        }
    }

    #[test]
    fn a_said_without_the_key_keeps_the_task_and_one_with_null_clears_it() {
        let mut state = State::default();
        let mother = task(&mut state, 1, "Plan the trip");
        let doc = add(&mut state, 2, "dev_a", Some(mother), "d-0001", None, None);
        assert_eq!(state.docs[&doc].with_task, Some(mother));
        assert_eq!(state.docs[&doc].with_task_at, Some(at(2)));

        let mut quiet = Said::of(
            "# Plan

Words, edited.
",
        );
        quiet.with_task = None;
        let wire = through_the_wire(&quiet);
        assert!(!wire.as_object().unwrap().contains_key("with_task"));
        tell(
            &mut state,
            5,
            "dev_old",
            Op::DocSaid {
                id: doc,
                d: said_from(wire),
            },
        );
        assert_eq!(state.docs[&doc].with_task, Some(mother));
        assert_eq!(state.docs[&doc].with_task_at, Some(at(2)));

        let mut wire = through_the_wire(&quiet);
        wire.as_object_mut()
            .unwrap()
            .insert("with_task".into(), serde_json::Value::Null);
        let cleared = said_from(wire);
        assert_eq!(cleared.with_task, Some(None));
        tell(
            &mut state,
            6,
            "dev_a",
            Op::DocSaid {
                id: doc,
                d: cleared,
            },
        );
        assert_eq!(state.docs[&doc].with_task, None);
    }

    fn crowd(routines: bool, all_closed: bool) -> (State, Vec<DocId>) {
        let mut state = State::default();
        let mut ids: Vec<Ulid> = Vec::new();
        let mut turns: Vec<Ulid> = Vec::new();
        let mut prev: Option<Ulid> = None;
        for n in 0..5000usize {
            let id = Ulid::generate();
            let mut d = TaskAdd::new(format!("Task {n}"), "a0");
            if routines && n < 1000 {
                if n % 10 != 0 {
                    d.after = prev;
                }
                prev = Some(id);
                turns.push(id);
            }
            tell(&mut state, 1, "dev_a", Op::TaskAdd { id, d });
            ids.push(id);
        }
        // Close what documents will name (plain ones and every turn of the routines).
        for (n, id) in ids.iter().enumerate() {
            if all_closed || n % 2 == 0 || (routines && n < 1000) {
                done(&mut state, 2, *id);
            }
        }
        let docs = (0..2000usize)
            .map(|n| {
                let named = if routines && n % 2 == 0 {
                    turns[(n / 2) % turns.len()]
                } else {
                    ids[1000 + (n * 7) % 4000]
                };
                add(
                    &mut state,
                    1,
                    "dev_a",
                    Some(named),
                    &format!("d-{n:04}"),
                    None,
                    None,
                )
            })
            .collect();
        (state, docs)
    }

    #[test]
    #[ignore = "timing, run by hand with --release; it fails to show the figures"]
    fn timing_of_the_three_questions_over_every_document() {
        let mut figures = Vec::new();
        for (shape, routines, all_closed) in [
            ("no routines", false, false),
            ("routines of 10", true, false),
            ("routines, all closed", true, true),
        ] {
            let (state, docs) = crowd(routines, all_closed);
            let mut hits = 0;
            let started = std::time::Instant::now();
            for id in &docs {
                let kept = &state.docs[id];
                hits += usize::from(state.gone_with_its_mother(kept))
                    + usize::from(state.waits_for_its_mother(kept))
                    + usize::from(state.closed_with_its_task(kept));
            }
            let took = started.elapsed();
            figures.push(format!(
                "{shape}: {:.2} ms per pass over {} docs ({hits} hits)",
                took.as_secs_f64() * 1000.0,
                docs.len()
            ));
        }
        // The core must not print, so the figures come out as the failure they are read from.
        panic!(
            "{}",
            figures.join(
                "
"
            )
        );
    }

    #[test]
    fn a_cycle_in_after_neither_hangs_nor_disagrees_with_owner() {
        let mut state = State::default();
        let a = task(&mut state, 1, "A");
        let b = task(&mut state, 1, "B");
        for (id, after) in [(a, b), (b, a)] {
            state.tasks.get_mut(&id).unwrap().after = Some(after);
        }
        done(&mut state, 2, a);
        done(&mut state, 2, b);
        let doc = add(&mut state, 1, "dev_a", Some(a), "d-0001", None, None);
        let kept = &state.docs[&doc];
        let first = crate::task_docs::owner(&state, a);
        assert!(first == a || first == b);
        let gone = state.gone_with_its_mother(kept);
        let waits = state.waits_for_its_mother(kept);
        assert!(!(gone && waits), "never both");
        assert_eq!(state.gone_with_its_mother(kept), gone, "stable");
        assert_eq!(state.waits_for_its_mother(kept), waits, "stable");
        let _ = crate::task_docs::behind(&state);
    }

    #[test]
    fn a_routine_takes_its_document_only_once_every_turn_is_closed() {
        let mut state = State::default();
        let first = task(&mut state, 1, "Weekly");
        let mut d = TaskAdd::new("Weekly", "a0");
        d.after = Some(first);
        let later = Ulid::generate();
        tell(&mut state, 1, "dev_a", Op::TaskAdd { id: later, d });
        let doc = add(&mut state, 1, "dev_a", Some(first), "d-0001", None, None);
        done(&mut state, 2, first);
        assert!(!state.gone_with_its_mother(&state.docs[&doc]));
        assert!(!away(&state, doc));

        done(&mut state, 3, later);
        assert!(state.gone_with_its_mother(&state.docs[&doc]));
        assert!(!state.waits_for_its_mother(&state.docs[&doc]));

        // A line written after the last turn closed waits for the next closing.
        tell(
            &mut state,
            4,
            "dev_a",
            Op::DocSaid {
                id: doc,
                d: Said::of(
                    "# Plan
",
                ),
            },
        );
        let said = Said::of(&body(first));
        tell(&mut state, 5, "dev_a", Op::DocSaid { id: doc, d: said });
        let kept = &state.docs[&doc];
        assert!(kept.with_task_at.unwrap() > state.tasks[&later].completed_at.unwrap());
        assert!(state.waits_for_its_mother(kept));
        assert!(!state.gone_with_its_mother(kept));
    }
}
