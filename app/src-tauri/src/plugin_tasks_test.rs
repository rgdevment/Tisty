use std::collections::BTreeMap;

use tisty_core::event::{DeviceKind, Event, ListAdd, StepAdd};
use tisty_core::model::StepId;
use tisty_plugin::bridge::METHODS;
use tisty_plugin::calls::tasks::{LONGEST_NOTE, LONGEST_TITLE, MOST_STEPS};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

use super::*;

fn agent() -> DeviceId {
    DeviceId("dev_agent".into())
}

fn person() -> DeviceId {
    DeviceId("dev_laptop".into())
}

fn put(state: &mut State, who: &DeviceId, op: Op) {
    state.apply(&Event::new(who.clone(), jiff::Timestamp::now(), op));
}

fn seated() -> State {
    let mut state = State::default();
    put(
        &mut state,
        &agent(),
        Op::DeviceJoin {
            d: agent(),
            k: Some(DeviceKind::Agent),
            p: None,
        },
    );
    state
}

fn list(state: &mut State, name: &str) -> ListId {
    let id = Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: "a0".into(),
        color: None,
    };
    put(state, &person(), Op::ListAdd { id, d });
    id
}

fn task_by(
    state: &mut State,
    who: &DeviceId,
    title: &str,
    list: Option<ListId>,
    for_person: bool,
) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.list = list;
    d.for_person = for_person;
    put(state, who, Op::TaskAdd { id, d });
    id
}

fn step_in(state: &mut State, who: &DeviceId, task: TaskId, text: &str) -> StepId {
    let step = Ulid::generate();
    let d = StepAdd {
        step,
        text: text.into(),
        order: "a0".into(),
    };
    put(state, who, Op::StepAdd { id: task, d });
    step
}

fn holding(reach: Reach, within: Option<String>) -> Installed {
    let granted = vec![Grant {
        id: PERMISSION.to_owned(),
        required: true,
        reach,
        within,
    }];
    Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn writer() -> Installed {
    holding(Reach::Everything, None)
}

fn only(list: ListId) -> Installed {
    holding(Reach::List(list.to_string()), None)
}

fn plan(
    state: &State,
    record: &Installed,
    method: Method,
    args: Value,
) -> Result<Planned, Refused> {
    planned(state, record, Some(&agent()), method, &args).map_err(|fault| fault.why)
}

fn refused(state: &State, record: &Installed, method: Method, args: Value) -> Option<Refused> {
    plan(state, record, method, args).err()
}

fn run(state: &mut State, method: Method, args: Value) -> Planned {
    let said = plan(state, &writer(), method, args).unwrap();
    for op in &said.ops {
        put(state, &agent(), op.clone());
    }
    said
}

fn made_for_the_agents(state: &mut State, args: Value) -> TaskId {
    let mut planned = plan(state, &writer(), Method::TasksCreate, args).unwrap();
    for op in &mut planned.ops {
        if let Op::TaskAdd { d, .. } = op {
            d.for_person = false;
        }
        put(state, &agent(), op.clone());
    }
    planned.named
}

fn day_of(spec: &DateSpec) -> String {
    spec.at.date().to_string()
}

#[test]
fn on_a_persons_task_a_note_is_allowed() {
    let mut state = seated();
    let mine = task_by(&mut state, &person(), "pay the rent", None, true);

    let said = plan(
        &state,
        &writer(),
        Method::TasksAddNote,
        json!({"task": mine.to_string(), "text": "the landlord moved the date"}),
    )
    .unwrap();

    let [Op::TaskLog { id, d }] = said.ops.as_slice() else {
        panic!("{:?}", said.ops);
    };
    assert_eq!(*id, mine);
    assert_eq!(said.named, d.entry);
    assert_ne!(said.named, mine);
}

#[test]
fn on_a_persons_task_ticking_a_step_is_denied_and_so_is_unticking_one() {
    let mut state = seated();
    let mine = task_by(&mut state, &person(), "pay the rent", None, true);
    let step = step_in(&mut state, &person(), mine, "transfer");

    for key in ["tick", "untick"] {
        let args = json!({"task": mine.to_string(), key: [step.to_string()]});
        assert_eq!(
            refused(&state, &writer(), Method::TasksUpdateSteps, args),
            Some(Refused::Unfit),
            "{key}"
        );
    }
}

#[test]
fn on_a_persons_task_only_a_note_passes_and_no_other_write_does() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let mine = task_by(&mut state, &person(), "pay the rent", None, true);
    let id = mine.to_string();

    for args in [
        json!({"id": id, "title": "pay the rent early"}),
        json!({"id": id, "day": "2026-12-24", "deadline": "2026-12-31"}),
        json!({"id": id, "list": home.to_string()}),
    ] {
        assert_eq!(
            refused(&state, &writer(), Method::TasksUpdate, args.clone()),
            Some(Refused::Unfit),
            "{args}"
        );
    }
    let add = json!({"task": id, "add": ["call the bank"]});
    assert_eq!(
        refused(&state, &writer(), Method::TasksUpdateSteps, add),
        Some(Refused::Unfit)
    );
    let note = json!({"task": id, "text": "hello"});
    assert!(plan(&state, &writer(), Method::TasksAddNote, note).is_ok());
}

#[test]
fn the_provisional_layer_lets_only_a_note_through_on_a_persons_task() {
    let mut state = seated();
    let mine = task_by(&mut state, &person(), "pay the rent", None, true);
    let own = task_by(&mut state, &agent(), "water", None, false);
    let step = step_in(&mut state, &agent(), own, "fill");
    let log = |id| Op::TaskLog {
        id,
        d: LogAdd::new(Ulid::generate(), "hello"),
    };
    let rename = |id| Op::TaskUpdate {
        id,
        d: TaskPatch {
            title: Some("new".into()),
            ..Default::default()
        },
    };
    let add = |id| Op::StepAdd {
        id,
        d: StepAdd {
            step: Ulid::generate(),
            text: "x".into(),
            order: "a1".into(),
        },
    };

    assert!(only_notes_on_the_persons(&state, &log(mine)));
    assert!(!only_notes_on_the_persons(&state, &rename(mine)));
    assert!(!only_notes_on_the_persons(&state, &add(mine)));
    assert!(only_notes_on_the_persons(&state, &log(own)));
    assert!(only_notes_on_the_persons(&state, &rename(own)));
    assert!(only_notes_on_the_persons(&state, &add(own)));
    assert!(only_notes_on_the_persons(
        &state,
        &Op::StepDone {
            id: own,
            d: StepRef { step }
        }
    ));
    let unknown = Ulid::generate();
    assert!(only_notes_on_the_persons(&state, &rename(unknown)));
    assert!(only_notes_on_the_persons(&state, &log(unknown)));
}

#[test]
fn no_bridge_method_closes_or_deletes_a_task() {
    let names: Vec<&str> = METHODS
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| name.starts_with("tasks."))
        .collect();
    assert_eq!(
        names,
        [
            "tasks.list",
            "tasks.get",
            "tasks.create",
            "tasks.update",
            "tasks.updateSteps",
            "tasks.addNote",
            "tasks.search",
            "tasks.listLists",
            "tasks.listRecords",
            "tasks.listNotes"
        ]
    );

    let mut state = seated();
    let own = made_for_the_agents(&mut state, json!({"title": "water the plants"}));
    let step = step_in(&mut state, &agent(), own, "fill the can");
    let id = own.to_string();
    let every_ask = [
        (Method::TasksCreate, json!({"title": "x", "steps": ["a"]})),
        (
            Method::TasksUpdate,
            json!({"id": id, "title": "y", "day": "2026-12-24", "deadline": null}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id, "add": ["b"], "tick": [step.to_string()]}),
        ),
        (
            Method::TasksAddNote,
            json!({"task": id, "text": "done and dusted"}),
        ),
    ];
    for (method, args) in every_ask {
        let said = plan(&state, &writer(), method, args).unwrap();
        for op in &said.ops {
            assert!(
                !matches!(
                    op,
                    Op::TaskDone { .. }
                        | Op::TaskResolve { .. }
                        | Op::TaskDrop { .. }
                        | Op::TaskHide { .. }
                        | Op::TaskUnresolve { .. }
                ),
                "{method:?} planned {op:?}"
            );
        }
    }
}

#[test]
fn with_no_agent_seated_every_write_is_closed() {
    let mut state = seated();
    let own = task_by(&mut state, &agent(), "water the plants", None, false);
    let id = own.to_string();
    let asks = [
        (Method::TasksCreate, json!({"title": "x"})),
        (Method::TasksUpdate, json!({"id": id, "title": "y"})),
        (Method::TasksUpdateSteps, json!({"task": id, "add": ["b"]})),
        (Method::TasksAddNote, json!({"task": id, "text": "hello"})),
    ];

    for (method, args) in asks {
        let said = planned(&state, &writer(), None, method, &args).err();
        assert_eq!(said, Some(Refused::AgentsOff.into()), "{method:?}");
    }
}

#[test]
fn a_task_outside_the_granted_list_is_denied_for_every_write() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let outside = task_by(&mut state, &agent(), "file the report", Some(work), false);
    let step = step_in(&mut state, &agent(), outside, "draft");
    let loose = task_by(&mut state, &agent(), "loose end", None, false);
    let record = only(home);

    for id in [outside, loose] {
        let id = id.to_string();
        let asks = [
            (Method::TasksUpdate, json!({"id": id, "title": "y"})),
            (Method::TasksUpdateSteps, json!({"task": id, "add": ["b"]})),
            (
                Method::TasksUpdateSteps,
                json!({"task": id, "tick": [step.to_string()]}),
            ),
            (Method::TasksAddNote, json!({"task": id, "text": "hello"})),
        ];
        for (method, args) in asks {
            assert_eq!(
                refused(&state, &record, method, args),
                Some(Refused::Missing),
                "{method:?}"
            );
        }
    }
}

#[test]
fn a_move_to_a_list_outside_reach_is_denied_even_from_a_list_inside_it() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let inside = task_by(&mut state, &agent(), "water", Some(home), false);

    let said = refused(
        &state,
        &only(home),
        Method::TasksUpdate,
        json!({"id": inside.to_string(), "list": work.to_string()}),
    );

    assert_eq!(said, Some(Refused::Missing));
}

#[test]
fn creating_in_a_list_outside_reach_is_denied_and_with_no_list_where_none_is_reached_is_invalid() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let record = only(home);

    assert_eq!(
        refused(
            &state,
            &record,
            Method::TasksCreate,
            json!({"title": "x", "list": work.to_string()})
        ),
        Some(Refused::Missing)
    );
    assert_eq!(
        refused(&state, &record, Method::TasksCreate, json!({"title": "x"})),
        Some(Refused::Invalid)
    );
    let in_reach = plan(
        &state,
        &record,
        Method::TasksCreate,
        json!({"title": "x", "list": home.to_string()}),
    )
    .unwrap();
    assert!(matches!(
        &in_reach.ops[0],
        Op::TaskAdd { d, .. } if d.list == Some(home)
    ));
}

#[test]
fn the_list_the_person_chose_narrows_a_wider_reach() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let at_home = task_by(&mut state, &agent(), "water", Some(home), false);
    let at_work = task_by(&mut state, &agent(), "report", Some(work), false);
    let record = holding(Reach::Everything, Some(home.to_string()));

    let note = |task: TaskId| json!({"task": task.to_string(), "text": "hello"});

    assert!(plan(&state, &record, Method::TasksAddNote, note(at_home)).is_ok());
    assert_eq!(
        refused(&state, &record, Method::TasksAddNote, note(at_work)),
        Some(Refused::Missing)
    );
}

#[test]
fn an_archived_list_and_an_unknown_one_are_denied_and_what_is_no_id_is_invalid() {
    let mut state = seated();
    let old = list(&mut state, "Old");
    put(&mut state, &person(), Op::ListArchive { id: old });

    assert_eq!(
        refused(
            &state,
            &writer(),
            Method::TasksCreate,
            json!({"title": "x", "list": old.to_string()})
        ),
        Some(Refused::Missing)
    );
    for (said, why) in [
        (Ulid::generate().to_string(), Refused::Missing),
        ("not a list".to_owned(), Refused::Invalid),
    ] {
        assert_eq!(
            refused(
                &state,
                &writer(),
                Method::TasksCreate,
                json!({"title": "x", "list": said})
            ),
            Some(why)
        );
    }
}

#[test]
fn a_closed_task_is_locked_and_a_hidden_dropped_or_unknown_one_is_missing() {
    let mut state = seated();
    let done = task_by(&mut state, &agent(), "done", None, false);
    let hidden = task_by(&mut state, &agent(), "hidden", None, false);
    let dropped = task_by(&mut state, &agent(), "dropped", None, false);
    put(
        &mut state,
        &person(),
        Op::TaskDone {
            id: done,
            filled: false,
        },
    );
    put(&mut state, &person(), Op::TaskHide { id: hidden });
    put(&mut state, &person(), Op::TaskDrop { id: dropped });

    for (id, why) in [
        (done, Refused::Locked),
        (hidden, Refused::Missing),
        (dropped, Refused::Missing),
        (Ulid::generate(), Refused::Missing),
    ] {
        let args = json!({"task": id.to_string(), "text": "hello"});
        assert_eq!(
            refused(&state, &writer(), Method::TasksAddNote, args),
            Some(why),
            "{id}"
        );
    }
}

#[test]
fn a_task_the_plugin_creates_is_the_persons_and_takes_only_its_notes() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let made = run(
        &mut state,
        Method::TasksCreate,
        json!({"title": "plan the trip", "list": home.to_string(), "steps": ["book"], "day": "2026-12-24"}),
    );
    let id = made.named;
    let task = &state.tasks[&id];
    assert!(!state.agents_own(task));
    assert_eq!((task.list, task.steps.len()), (Some(home), 1));
    let step = task.steps[0].id.to_string();

    for (method, args) in [
        (
            Method::TasksUpdate,
            json!({"id": id.to_string(), "title": "x"}),
        ),
        (
            Method::TasksUpdate,
            json!({"id": id.to_string(), "day": "2026-12-25"}),
        ),
        (
            Method::TasksUpdate,
            json!({"id": id.to_string(), "deadline": null, "day": null}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id.to_string(), "add": ["pay"]}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id.to_string(), "tick": [step]}),
        ),
    ] {
        assert_eq!(
            refused(&state, &writer(), method, args.clone()),
            Some(Refused::Unfit),
            "{args}"
        );
    }
    let note = json!({"task": id.to_string(), "text": "tickets are on sale"});
    run(&mut state, Method::TasksAddNote, note);
    assert_eq!(
        state.tasks[&id].log.last().unwrap().body,
        "tickets are on sale"
    );
}

#[test]
fn on_a_task_the_agents_own_the_whole_contract_works() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let errands = list(&mut state, "Errands");
    let id = made_for_the_agents(
        &mut state,
        json!({"title": "  plan the trip  ", "list": home.to_string(), "steps": ["book", "pack"]}),
    );
    let key = id.to_string();
    let task = &state.tasks[&id];
    assert_eq!(task.title, "plan the trip");
    assert_eq!(task.list, Some(home));
    assert_eq!(task.created_by.as_ref(), Some(&agent()));
    let texts: Vec<&str> = task.steps.iter().map(|one| one.text.as_str()).collect();
    assert_eq!(texts, ["book", "pack"]);
    assert!(task.steps[0].order < task.steps[1].order);

    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "title": "plan the big trip"}),
    );
    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "day": "2026-12-24", "deadline": "2026-12-31"}),
    );
    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "list": errands.to_string()}),
    );
    let task = &state.tasks[&id];
    assert_eq!(task.title, "plan the big trip");
    assert_eq!(
        task.date.as_ref().map(day_of).as_deref(),
        Some("2026-12-24")
    );
    assert_eq!(
        task.deadline.as_ref().map(day_of).as_deref(),
        Some("2026-12-31")
    );
    assert_eq!(task.list, Some(errands));

    run(
        &mut state,
        Method::TasksUpdateSteps,
        json!({"task": key, "add": ["pay"]}),
    );
    let steps: Vec<StepId> = state.tasks[&id].steps.iter().map(|one| one.id).collect();
    assert_eq!(steps.len(), 3);
    assert_eq!(state.tasks[&id].steps[2].text, "pay");
    assert!(state.tasks[&id].steps[1].order < state.tasks[&id].steps[2].order);

    run(
        &mut state,
        Method::TasksUpdateSteps,
        json!({"task": key, "tick": [steps[0].to_string(), steps[1].to_string()]}),
    );
    assert!(state.tasks[&id].steps[0].done && state.tasks[&id].steps[1].done);

    run(
        &mut state,
        Method::TasksUpdateSteps,
        json!({"task": key, "untick": [steps[1].to_string()]}),
    );
    assert!(state.tasks[&id].steps[0].done && !state.tasks[&id].steps[1].done);

    run(
        &mut state,
        Method::TasksAddNote,
        json!({"task": key, "text": "tickets bought"}),
    );
    assert_eq!(state.tasks[&id].log.last().unwrap().body, "tickets bought");
}

#[test]
fn a_null_day_clears_it_and_asking_for_the_list_and_title_it_has_plans_nothing() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let id = made_for_the_agents(
        &mut state,
        json!({"title": "water", "list": home.to_string()}),
    );
    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": id.to_string(), "day": "2026-12-24"}),
    );
    assert!(state.tasks[&id].date.is_some());

    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": id.to_string(), "day": null}),
    );
    assert!(state.tasks[&id].date.is_none());

    for same in [
        json!({"id": id.to_string(), "list": home.to_string()}),
        json!({"id": id.to_string(), "title": "water"}),
        json!({"id": id.to_string(), "title": " water ", "list": home.to_string(), "day": null}),
    ] {
        let said = planned(
            &state,
            &writer(),
            Some(&agent()),
            Method::TasksUpdate,
            &same,
        )
        .unwrap();
        assert!(said.ops.is_empty(), "{same}");
        assert_eq!((said.named, said.about), (id, id));
    }
}

#[test]
fn asking_for_the_list_it_has_with_a_new_title_plans_the_title_alone() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let id = made_for_the_agents(
        &mut state,
        json!({"title": "water", "list": home.to_string()}),
    );
    let args = json!({"id": id.to_string(), "title": "water the plants", "list": home.to_string()});

    let said = planned(
        &state,
        &writer(),
        Some(&agent()),
        Method::TasksUpdate,
        &args,
    )
    .unwrap();

    assert!(
        matches!(&said.ops[..], [Op::TaskUpdate { d, .. }] if d.title.as_deref() == Some("water the plants"))
    );
}

#[test]
fn bad_input_to_create_is_invalid() {
    let state = seated();
    let too_long = "x".repeat(LONGEST_TITLE + 1);
    let long_step = "x".repeat(LONGEST_STEP + 1);
    let many_steps = vec!["a"; MOST_STEPS + 1];

    for args in [
        json!({}),
        json!({"title": ""}),
        json!({"title": "   "}),
        json!({"title": 7}),
        json!({"title": too_long}),
        json!({"title": "x", "steps": "one"}),
        json!({"title": "x", "steps": [""]}),
        json!({"title": "x", "steps": [3]}),
        json!({"title": "x", "steps": [long_step]}),
        json!({"title": "x", "steps": many_steps}),
        json!({"title": "x", "list": 5}),
    ] {
        assert_eq!(
            refused(&state, &writer(), Method::TasksCreate, args.clone()),
            Some(Refused::Invalid),
            "{args}"
        );
    }
    let at_the_edge = json!({
        "title": "x".repeat(LONGEST_TITLE),
        "steps": vec!["a"; MOST_STEPS],
    });
    assert!(plan(&state, &writer(), Method::TasksCreate, at_the_edge).is_ok());
}

#[test]
fn bad_input_to_update_steps_and_note_is_invalid() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "water", "steps": ["fill"]}));
    let known = id.to_string();
    let too_long = "x".repeat(LONGEST_NOTE + 1);

    let asks = [
        (Method::TasksUpdate, json!({})),
        (Method::TasksUpdate, json!({"id": "nope", "title": "y"})),
        (Method::TasksUpdate, json!({"id": known})),
        (Method::TasksUpdate, json!({"id": known, "title": ""})),
        (Method::TasksUpdate, json!({"id": known, "day": "tomorrow"})),
        (Method::TasksUpdate, json!({"id": known, "day": 5})),
        (
            Method::TasksUpdate,
            json!({"id": known, "deadline": "2026-13-45"}),
        ),
        (Method::TasksUpdateSteps, json!({"task": known})),
        (
            Method::TasksUpdateSteps,
            json!({"task": known, "add": [""]}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": known, "tick": ["junk"]}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": known, "tick": [Ulid::generate().to_string()]}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": known, "untick": [Ulid::generate().to_string()]}),
        ),
        (Method::TasksAddNote, json!({"task": known})),
        (Method::TasksAddNote, json!({"task": known, "text": "  "})),
        (
            Method::TasksAddNote,
            json!({"task": known, "text": too_long}),
        ),
        (Method::TasksAddNote, json!({"text": "hello"})),
    ];
    for (method, args) in asks {
        assert_eq!(
            refused(&state, &writer(), method, args.clone()),
            Some(Refused::Invalid),
            "{method:?} {args}"
        );
    }
    let at_the_edge = json!({"task": known, "text": "x".repeat(LONGEST_NOTE)});
    assert!(plan(&state, &writer(), Method::TasksAddNote, at_the_edge).is_ok());
}

#[test]
fn a_method_that_is_not_a_write_is_unknown_here() {
    let state = seated();

    assert_eq!(
        refused(&state, &writer(), Method::TasksList, json!({})),
        Some(Refused::Unknown)
    );
}

fn stored() -> (tempfile::TempDir, Paths) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    (tmp, paths)
}

fn seeded(paths: &Paths) -> (ListId, TaskId, StepId) {
    let mut agents = Store::open(paths.store(), agent()).unwrap();
    agents
        .append(Op::DeviceJoin {
            d: agent(),
            k: Some(DeviceKind::Agent),
            p: None,
        })
        .unwrap();
    let mut mine = Store::open(paths.store(), person()).unwrap();
    let home = Ulid::generate();
    let d = ListAdd {
        name: "Home".into(),
        order: "a0".into(),
        color: None,
    };
    mine.append(Op::ListAdd { id: home, d }).unwrap();
    let task = Ulid::generate();
    let mut d = TaskAdd::new("pay the rent", "a0");
    d.list = Some(home);
    d.for_person = true;
    mine.append(Op::TaskAdd { id: task, d }).unwrap();
    let step = Ulid::generate();
    let d = StepAdd {
        step,
        text: "transfer".into(),
        order: "a0".into(),
    };
    mine.append(Op::StepAdd { id: task, d }).unwrap();
    (home, task, step)
}

fn replayed(paths: &Paths) -> (State, Vec<Event>) {
    let events = tisty_core::store::read_all(paths.store()).unwrap();
    (State::replay(&events), events)
}

#[test]
fn a_note_written_through_the_store_carries_the_plugin_and_the_agent_device() {
    let (_tmp, paths) = stored();
    let (_home, task, _step) = seeded(&paths);
    let (state, _) = replayed(&paths);
    let record = writer();
    let args = json!({"task": task.to_string(), "text": "the landlord moved the date"});

    let said = planned(&state, &record, Some(&agent()), Method::TasksAddNote, &args).unwrap();
    let done = written(&paths, &agent(), &record, said).unwrap();
    assert_eq!(done.told, Some(task));
    let reply = done.said;

    let (state, events) = replayed(&paths);
    let logged: Vec<&Event> = events
        .iter()
        .filter(|one| matches!(one.op, Op::TaskLog { .. }))
        .collect();
    assert_eq!(logged.len(), 1);
    assert_eq!(logged[0].device, agent());
    assert_eq!(logged[0].via.as_deref(), Some("plugin:kanban-board"));
    let entry = state.tasks[&task].log.last().unwrap();
    assert_eq!(entry.body, "the landlord moved the date");
    assert_eq!(entry.by.as_ref(), Some(&agent()));
    assert_eq!(reply, json!({"id": entry.id.to_string()}));
}

#[test]
fn asking_for_what_a_task_already_says_answers_its_id_writes_nothing_and_tells_nobody() {
    let (_tmp, paths) = stored();
    let (home, _task, _step) = seeded(&paths);
    let record = writer();
    let asked = |method, args: Value| {
        let (state, _) = replayed(&paths);
        let plan = planned(&state, &record, Some(&agent()), method, &args).unwrap();
        written(&paths, &agent(), &record, plan).unwrap()
    };
    let own = Ulid::generate();
    let mut d = TaskAdd::new("water", "a0");
    d.list = Some(home);
    Store::open(paths.store(), agent())
        .unwrap()
        .append(Op::TaskAdd { id: own, d })
        .unwrap();
    let says = json!({"id": own.to_string(), "title": "water", "list": home.to_string(), "day": "2026-12-24"});
    let made = asked(Method::TasksUpdate, says.clone());
    let before = replayed(&paths).1.len();

    let same = asked(Method::TasksUpdate, says);

    assert!(made.told.is_some());
    assert_eq!(same.told, None);
    assert_eq!(same.said, made.said);
    assert_eq!(replayed(&paths).1.len(), before);
}

#[test]
fn a_task_created_through_the_store_replays_with_its_steps_in_the_list() {
    let (_tmp, paths) = stored();
    let (home, _task, _step) = seeded(&paths);
    let (state, _) = replayed(&paths);
    let record = only(home);
    let args =
        json!({"title": "plan the trip", "list": home.to_string(), "steps": ["book", "pack"]});

    let said = planned(&state, &record, Some(&agent()), Method::TasksCreate, &args).unwrap();
    let reply = written(&paths, &agent(), &record, said).unwrap().said;

    let id: TaskId = reply["id"].as_str().unwrap().parse().unwrap();
    let (state, events) = replayed(&paths);
    let task = &state.tasks[&id];
    assert_eq!(task.title, "plan the trip");
    assert_eq!(task.list, Some(home));
    assert_eq!(task.created_by.as_ref(), Some(&agent()));
    let texts: Vec<&str> = task.steps.iter().map(|one| one.text.as_str()).collect();
    assert_eq!(texts, ["book", "pack"]);
    assert!(
        !state.agents_own(task),
        "the signature takes it from nobody"
    );
    let ours: Vec<&Event> = events
        .iter()
        .filter(|one| one.device == agent() && one.entity_id() == Some(id))
        .collect();
    assert_eq!(ours.len(), 3);
    assert!(
        ours.iter()
            .all(|one| one.via.as_deref() == Some("plugin:kanban-board"))
    );
}

#[test]
fn a_tick_on_the_persons_task_never_reaches_the_store() {
    let (_tmp, paths) = stored();
    let (_home, task, step) = seeded(&paths);
    let (state, events) = replayed(&paths);
    let args = json!({"task": task.to_string(), "tick": [step.to_string()]});

    let said = planned(
        &state,
        &writer(),
        Some(&agent()),
        Method::TasksUpdateSteps,
        &args,
    );

    assert_eq!(said.err(), Some(Refused::Unfit.into()));
    let (_, after) = replayed(&paths);
    assert_eq!(after.len(), events.len());
}

#[test]
fn a_task_already_said_done_takes_a_note_or_a_day_and_nothing_else() {
    let mut state = seated();
    let task = made_for_the_agents(&mut state, json!({"title": "ship it", "steps": ["pack"]}));
    let step = state.tasks[&task].steps[0].id;
    put(
        &mut state,
        &agent(),
        Op::TaskResolve {
            id: task,
            d: tisty_core::event::Resolve::new(Ulid::generate()).as_word(true),
        },
    );
    assert!(state.tasks[&task].resolved.is_some());
    let id = task.to_string();

    for (method, args) in [
        (
            Method::TasksUpdateSteps,
            json!({"task": id, "add": ["one more"]}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id, "tick": [step.to_string()]}),
        ),
        (Method::TasksUpdate, json!({"id": id, "title": "other"})),
        (
            Method::TasksUpdate,
            json!({"id": id, "title": "other", "day": "2027-02-01"}),
        ),
    ] {
        assert_eq!(
            refused(&state, &writer(), method, args.clone()),
            Some(Refused::Unfit),
            "{args}"
        );
    }
    for (method, args) in [
        (Method::TasksAddNote, json!({"task": id, "text": "seen"})),
        (Method::TasksUpdate, json!({"id": id, "day": "2027-02-01"})),
    ] {
        assert_eq!(
            refused(&state, &writer(), method, args.clone()),
            None,
            "{args}"
        );
    }
}

#[test]
fn control_characters_are_invalid_everywhere_and_a_new_line_or_tab_is_not() {
    let mut state = seated();
    let task = made_for_the_agents(&mut state, json!({"title": "plain"}));
    let id = task.to_string();

    for said in ["a\u{1b}[2Jb", "a\u{0}b", "a\rb", "a\u{9b}b"] {
        for (method, args) in [
            (Method::TasksCreate, json!({"title": said})),
            (Method::TasksCreate, json!({"title": "x", "steps": [said]})),
            (Method::TasksUpdate, json!({"id": id, "title": said})),
            (Method::TasksUpdateSteps, json!({"task": id, "add": [said]})),
            (Method::TasksAddNote, json!({"task": id, "text": said})),
        ] {
            assert_eq!(
                refused(&state, &writer(), method, args.clone()),
                Some(Refused::Invalid),
                "{args}"
            );
        }
    }
    let body = json!({"task": id, "text": "one\n\ttwo"});
    assert_eq!(refused(&state, &writer(), Method::TasksAddNote, body), None);
}

fn floating_at(text: &str) -> DateSpec {
    DateSpec::floating(text.parse().unwrap(), "UTC")
}

#[test]
fn tasks_create_takes_a_day_a_deadline_and_an_hour() {
    let mut state = seated();

    let dated = made_for_the_agents(
        &mut state,
        json!({"title": "a", "day": "2026-12-24", "deadline": "2026-12-31"}),
    );
    let hours = made_for_the_agents(
        &mut state,
        json!({"title": "b", "day": "2026-12-24T09:30", "deadline": "2026-12-31T18:00"}),
    );
    let bare = made_for_the_agents(&mut state, json!({"title": "c"}));

    let task = &state.tasks[&dated];
    assert!(!task.date.as_ref().unwrap().has_time);
    assert_eq!(
        task.date.as_ref().map(day_of).as_deref(),
        Some("2026-12-24")
    );
    assert_eq!(
        task.deadline.as_ref().map(day_of).as_deref(),
        Some("2026-12-31")
    );
    let task = &state.tasks[&hours];
    let (day, deadline) = (task.date.as_ref().unwrap(), task.deadline.as_ref().unwrap());
    assert!(day.has_time && day.floating);
    assert_eq!(day.at.to_string(), "2026-12-24T09:30:00");
    assert_eq!(deadline.at.to_string(), "2026-12-31T18:00:00");
    assert!(state.tasks[&bare].date.is_none());
}

#[test]
fn tasks_create_with_a_bad_day_is_invalid() {
    let state = seated();

    for bad in [
        json!("tomorrow"),
        json!("2026-13-01"),
        json!("2026-12-24T25:00"),
        json!("2026-12-24T09:30:00"),
        json!("2026-12-24 09:30"),
        json!("2026-12-24T"),
        json!(20261224),
        json!(true),
    ] {
        for key in ["day", "deadline"] {
            let args = json!({"title": "x", key: bad});
            assert_eq!(
                refused(&state, &writer(), Method::TasksCreate, args),
                Some(Refused::Invalid),
                "{key} {bad}"
            );
        }
    }
}

#[test]
fn tasks_update_sets_an_hour_changes_a_day_and_null_clears_it() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t", "day": "2026-12-24"}));
    let key = id.to_string();

    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "day": "2026-12-25T08:15", "deadline": "2026-12-31T23:00"}),
    );
    let task = &state.tasks[&id];
    assert_eq!(
        task.date.as_ref().unwrap().at.to_string(),
        "2026-12-25T08:15:00"
    );
    assert!(task.date.as_ref().unwrap().has_time);
    assert_eq!(
        task.deadline.as_ref().unwrap().at.to_string(),
        "2026-12-31T23:00:00"
    );

    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "day": "2026-12-26"}),
    );
    let day = state.tasks[&id].date.clone().unwrap();
    assert!(!day.has_time);
    assert_eq!(day_of(&day), "2026-12-26");

    run(
        &mut state,
        Method::TasksUpdate,
        json!({"id": key, "day": null, "deadline": null}),
    );
    assert!(state.tasks[&id].date.is_none());
    assert!(state.tasks[&id].deadline.is_none());
}

#[test]
fn tasks_update_with_a_bad_day_is_invalid_and_plans_nothing() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"}));

    for bad in [
        json!("soon"),
        json!("2026-12-24T9:5x"),
        json!(7),
        json!([1]),
    ] {
        for key in ["day", "deadline"] {
            let args = json!({"id": id.to_string(), key: bad});
            assert_eq!(
                refused(&state, &writer(), Method::TasksUpdate, args),
                Some(Refused::Invalid),
                "{key} {bad}"
            );
        }
    }
}

#[test]
fn sending_back_what_tasks_get_told_writes_no_change_to_the_date() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"}));
    let tokyo = DateSpec::fixed("2026-12-21T09:30:00".parse().unwrap(), "Asia/Tokyo");
    let specs = [
        DateSpec::all_day("2026-12-24".parse().unwrap(), "America/Santiago"),
        floating_at("2026-12-24T09:30:00"),
        tokyo,
    ];
    for (day, deadline) in [
        (&specs[0], &specs[1]),
        (&specs[1], &specs[2]),
        (&specs[2], &specs[0]),
    ] {
        let patch = TaskPatch {
            date: Some(Some(day.clone())),
            deadline: Some(Some(deadline.clone())),
            ..Default::default()
        };
        put(&mut state, &person(), Op::TaskUpdate { id, d: patch });
        let told = &state.tasks[&id];
        let args = json!({
            "id": id.to_string(),
            "day": told.date.as_ref().map(when),
            "deadline": told.deadline.as_ref().map(when),
        });

        let said = plan(&state, &writer(), Method::TasksUpdate, args).unwrap();

        assert!(said.ops.is_empty(), "{said:?}");
    }
}

#[test]
fn sending_a_different_hour_than_told_writes_the_change() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"}));
    let tokyo = DateSpec::fixed("2026-12-21T09:30:00".parse().unwrap(), "Asia/Tokyo");
    let patch = TaskPatch {
        date: Some(Some(tokyo)),
        ..Default::default()
    };
    put(&mut state, &person(), Op::TaskUpdate { id, d: patch });
    let told = when(state.tasks[&id].date.as_ref().unwrap());
    let moved = format!("{}T23:59", &told[..10]);
    assert_ne!(moved, told);

    let said = plan(
        &state,
        &writer(),
        Method::TasksUpdate,
        json!({"id": id.to_string(), "day": moved}),
    )
    .unwrap();

    assert!(matches!(said.ops.as_slice(), [Op::TaskUpdate { .. }]));
}

#[test]
fn a_day_on_a_task_of_the_persons_is_refused_whether_or_not_it_is_the_one_it_has() {
    let mut state = seated();
    let id = Ulid::generate();
    let day = DateSpec::all_day("2026-12-24".parse().unwrap(), "UTC");
    let d = TaskAdd {
        date: Some(day),
        ..TaskAdd::new("theirs", "a0")
    };
    put(&mut state, &person(), Op::TaskAdd { id, d });
    for said in ["2026-12-24", "2026-12-25"] {
        let args = json!({"id": id.to_string(), "day": said});
        assert_eq!(
            refused(&state, &writer(), Method::TasksUpdate, args),
            Some(Refused::Unfit),
            "{said}"
        );
    }
}

fn fault_of(state: &State, record: &Installed, method: Method, args: Value) -> Fault {
    planned(state, record, Some(&agent()), method, &args).unwrap_err()
}

#[test]
fn an_optional_argument_said_as_null_is_refused_by_name() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"})).to_string();

    for field in ["list", "steps", "day", "deadline"] {
        let mut args = json!({"title": "x"});
        args[field] = Value::Null;
        assert_eq!(
            fault_of(&state, &writer(), Method::TasksCreate, args),
            Fault::invalid(field)
        );
    }
    for field in ["title", "list"] {
        let mut args = json!({"id": id});
        args[field] = Value::Null;
        assert_eq!(
            fault_of(&state, &writer(), Method::TasksUpdate, args),
            Fault::invalid(field)
        );
    }
}

#[test]
fn every_write_names_the_argument_of_the_wrong_type() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"})).to_string();
    let writes: [(Method, Value, &[&str]); 4] = [
        (
            Method::TasksCreate,
            json!({"title": "x"}),
            &["title", "list", "steps", "day", "deadline"],
        ),
        (
            Method::TasksUpdate,
            json!({"id": id, "title": "y"}),
            &["id", "title", "list", "day", "deadline"],
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id, "add": ["a"]}),
            &["task", "add", "tick", "untick"],
        ),
        (
            Method::TasksAddNote,
            json!({"task": id, "text": "a"}),
            &["task", "text"],
        ),
    ];

    for (method, good, fields) in writes {
        for field in fields {
            for bad in [json!(7), json!(true), json!({}), json!([7])] {
                let mut args = good.clone();
                args[*field] = bad;
                assert_eq!(
                    fault_of(&state, &writer(), method, args.clone()),
                    Fault::invalid(field),
                    "{method:?} {args}"
                );
            }
        }
    }
}

#[test]
fn no_write_takes_an_argument_it_does_not_know() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t"})).to_string();

    for (method, args) in [
        (Method::TasksCreate, json!({"title": "x", "body": "y"})),
        (
            Method::TasksUpdate,
            json!({"id": id, "title": "y", "body": "y"}),
        ),
        (
            Method::TasksUpdateSteps,
            json!({"task": id, "add": ["a"], "body": "y"}),
        ),
        (
            Method::TasksAddNote,
            json!({"task": id, "text": "a", "body": "y"}),
        ),
    ] {
        assert_eq!(
            fault_of(&state, &writer(), method, args),
            Fault::invalid("body"),
            "{method:?}"
        );
    }
}

#[test]
fn a_step_that_is_not_in_the_task_names_tick_or_untick() {
    let mut state = seated();
    let id = made_for_the_agents(&mut state, json!({"title": "t", "steps": ["a"]}));
    let other = made_for_the_agents(&mut state, json!({"title": "u", "steps": ["b"]}));
    let elsewhere = state.tasks[&other].steps[0].id.to_string();

    for field in ["tick", "untick"] {
        for step in [elsewhere.clone(), Ulid::generate().to_string()] {
            let mut args = json!({"task": id.to_string()});
            args[field] = json!([step]);
            assert_eq!(
                fault_of(&state, &writer(), Method::TasksUpdateSteps, args),
                Fault::invalid(field)
            );
        }
    }
}

#[test]
fn a_list_that_does_not_exist_and_one_out_of_reach_are_missing_alike() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let id = task_by(&mut state, &agent(), "water", Some(home), false).to_string();
    let record = only(home);
    let nowhere = Ulid::generate().to_string();

    for (method, mut args) in [
        (Method::TasksCreate, json!({"title": "x"})),
        (Method::TasksUpdate, json!({"id": id})),
    ] {
        args["list"] = json!(nowhere);
        assert_eq!(
            fault_of(&state, &record, method, args.clone()),
            Fault::from(Refused::Missing)
        );
        args["list"] = json!(work.to_string());
        assert_eq!(
            fault_of(&state, &record, method, args),
            Fault::from(Refused::Missing)
        );
    }
}

fn declared_examples(method: &str) -> Vec<(Value, Value)> {
    let document: Value = serde_json::from_str(include_str!(
        "../../../packages/tisty-api/contract/openrpc.json"
    ))
    .unwrap();
    let declared = document["methods"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == method)
        .unwrap();
    declared["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|example| {
            let args = example["params"]
                .as_array()
                .unwrap()
                .iter()
                .map(|one| {
                    (
                        one["name"].as_str().unwrap().to_owned(),
                        one["value"].clone(),
                    )
                })
                .collect::<serde_json::Map<_, _>>();
            (Value::Object(args), example["result"]["value"].clone())
        })
        .collect()
}

#[test]
fn every_declared_example_of_a_task_write_is_planned() {
    let mut state = seated();
    let home: ListId = "01JH2ZB7E5T8QH3MWK6XVN4D0R".parse().unwrap();
    let d = ListAdd {
        name: "Home".into(),
        order: "a0".into(),
        color: None,
    };
    put(&mut state, &person(), Op::ListAdd { id: home, d });
    let task: TaskId = "01JH2Z8Q4W3N7RV5KX0M9TCDEF".parse().unwrap();
    let d = TaskAdd::new("Vaccinate Rina", "a0");
    put(&mut state, &agent(), Op::TaskAdd { id: task, d });
    let d = StepAdd {
        step: "01JH2ZC1S9PJ6FAGY2B8E7KTXM".parse().unwrap(),
        text: "Book the visit".into(),
        order: "a0".into(),
    };
    put(&mut state, &agent(), Op::StepAdd { id: task, d });

    for (name, method) in [
        ("tasks.create", Method::TasksCreate),
        ("tasks.update", Method::TasksUpdate),
        ("tasks.updateSteps", Method::TasksUpdateSteps),
        ("tasks.addNote", Method::TasksAddNote),
    ] {
        let examples = declared_examples(name);
        assert!(!examples.is_empty(), "{name}");
        for (args, value) in examples {
            let said = plan(&state, &writer(), method, args.clone()).unwrap();
            assert!(!said.ops.is_empty(), "{name} {args}");
            assert!(value["id"].is_string(), "{name}");
        }
    }
}

fn opened() -> (tempfile::TempDir, Mutex<Session>) {
    let (tmp, paths) = stored();
    seeded(&paths);
    let session = Mutex::new(Session::at(paths).unwrap());
    {
        let mut now = held(&session);
        now.config.agent_id = Some(agent());
        now.reload().ok().unwrap();
        assert!(now.seated_agent().is_some());
    }
    (tmp, session)
}

fn asked_of(
    session: &Mutex<Session>,
    record: &Installed,
    method: Method,
    args: Value,
) -> Result<Value, Refused> {
    call(session, record, method, &args, &|| false)
        .map(|written| written.said)
        .map_err(|fault| fault.why)
}

fn events(session: &Mutex<Session>) -> usize {
    let paths = held(session).paths.clone();
    tisty_core::store::read_all(paths.store()).unwrap().len()
}

#[test]
fn a_community_plugin_writes_twenty_times_in_ten_seconds_whatever_the_method_and_is_then_busy() {
    let (_tmp, session) = opened();
    let record = writer();
    let create = || json!({"title": "water"});
    let made = asked_of(&session, &record, Method::TasksCreate, create()).unwrap();
    let id = made["id"].as_str().unwrap();
    for turn in 1..MOST_AT_A_TIME {
        let (method, args) = match turn % 3 {
            0 => (Method::TasksCreate, create()),
            1 => (
                Method::TasksUpdate,
                json!({"id": id, "title": format!("t{turn}")}),
            ),
            _ => (Method::TasksAddNote, json!({"task": id, "text": "noted"})),
        };
        asked_of(&session, &record, method, args).unwrap();
    }
    let written = events(&session);

    for (method, args) in [
        (Method::TasksCreate, create()),
        (
            Method::TasksAddNote,
            json!({"task": id, "text": "once more"}),
        ),
    ] {
        let said = asked_of(&session, &record, method, args);
        assert_eq!(said, Err(Refused::Busy), "{method:?}");
    }
    assert_eq!(events(&session), written);

    let mut other = writer();
    other.id = "other-board".to_owned();
    asked_of(&session, &other, Method::TasksCreate, create()).unwrap();
}

#[test]
fn one_of_tistys_own_writes_past_the_pace() {
    let (_tmp, session) = opened();
    let mut record = writer();
    record.id = "ideas".to_owned();
    record.provenance = Provenance::ReviewedToChangeTisty;
    assert!(record.is_official());

    for turn in 0..=MOST_AT_A_TIME + 4 {
        let said = asked_of(
            &session,
            &record,
            Method::TasksCreate,
            json!({"title": "x"}),
        );
        assert!(said.is_ok(), "{turn}: {said:?}");
    }
}

#[test]
fn a_closed_task_is_missing_out_of_reach_and_locked_only_to_who_reaches_it() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let done = task_by(&mut state, &agent(), "report", Some(work), false);
    let put_done = Op::TaskDone {
        id: done,
        filled: false,
    };
    put(&mut state, &person(), put_done);
    let note = json!({"task": done.to_string(), "text": "hello"});

    for (record, why) in [
        (only(home), Refused::Missing),
        (only(work), Refused::Locked),
    ] {
        assert_eq!(
            refused(&state, &record, Method::TasksAddNote, note.clone()),
            Some(why)
        );
    }
}

#[test]
fn a_plugin_may_write_again_once_the_while_is_past() {
    let mut pace = Pace::default();
    let record = writer();
    let now = Instant::now();
    for _ in 0..MOST_AT_A_TIME {
        pace.asked(&record, now).unwrap();
    }

    let soon = pace.asked(&record, now + A_WHILE - Duration::from_millis(1));
    let later = pace.asked(&record, now + A_WHILE);

    assert_eq!(soon, Err(Refused::Busy));
    assert_eq!(later, Ok(()));
}
