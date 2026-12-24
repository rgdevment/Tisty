use std::collections::BTreeMap;

use serde_json::{Value, json};
use tisty_core::Op;
use tisty_core::agent::through_plugin;
use tisty_core::event::{DeviceKind, Event, ListAdd, LogAdd, RecordAdd, StepAdd, TaskAdd};
use tisty_core::model::{ListId, LogId, StepId, TaskId};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;
use crate::plugin_bridge::Refused;

fn answered(
    state: &State,
    record: &Installed,
    method: Method,
    args: &Value,
) -> Result<Value, Refused> {
    super::answered(state, record, method, args).map_err(|fault| fault.why)
}

fn agent() -> DeviceId {
    DeviceId("dev_agent".into())
}

fn person() -> DeviceId {
    DeviceId("dev_laptop".into())
}

fn put(state: &mut State, who: &DeviceId, via: Option<&str>, op: Op) {
    let mut event = Event::new(who.clone(), jiff::Timestamp::now(), op);
    event.via = via.map(str::to_owned);
    state.apply(&event);
}

fn seated() -> State {
    let mut state = State::default();
    let join = Op::DeviceJoin {
        d: agent(),
        k: Some(DeviceKind::Agent),
        p: None,
    };
    put(&mut state, &agent(), None, join);
    state
}

fn list(state: &mut State, name: &str) -> ListId {
    let id = Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: "a0".into(),
        color: None,
    };
    put(state, &person(), None, Op::ListAdd { id, d });
    id
}

fn task(state: &mut State, title: &str, list: Option<ListId>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.list = list;
    put(state, &person(), None, Op::TaskAdd { id, d });
    id
}

fn step(state: &mut State, task: TaskId) -> StepId {
    let step = Ulid::generate();
    let d = StepAdd {
        step,
        text: "a step".into(),
        order: "a0".into(),
    };
    put(state, &person(), None, Op::StepAdd { id: task, d });
    step
}

fn note_as(
    state: &mut State,
    task: TaskId,
    who: &DeviceId,
    via: Option<&str>,
    add: LogAdd,
) -> LogId {
    let entry = add.entry;
    put(state, who, via, Op::TaskLog { id: task, d: add });
    entry
}

fn note(state: &mut State, task: TaskId, body: &str) -> LogId {
    let add = LogAdd::new(Ulid::generate(), body);
    note_as(state, task, &person(), None, add)
}

fn record_as(
    state: &mut State,
    task: TaskId,
    who: &DeviceId,
    via: Option<&str>,
    d: RecordAdd,
) -> Ulid {
    let id = d.record;
    put(state, who, via, Op::TaskRecord { id: task, d });
    id
}

fn pr(title: &str) -> RecordAdd {
    RecordAdd::new(Ulid::generate(), RecordKind::Pr, title, RecordStage::Open)
}

fn grant(id: &str, reach: Reach, within: Option<String>) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within,
    }
}

fn holding(granted: Vec<Grant>) -> Installed {
    Installed {
        id: "kanban-board".to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn reader() -> Installed {
    holding(vec![
        grant(PERMISSION, Reach::Everything, None),
        grant("tasks.read", Reach::Everything, None),
    ])
}

fn reading(journal: Reach, read: Reach) -> Installed {
    holding(vec![
        grant(PERMISSION, journal, None),
        grant("tasks.read", read, None),
    ])
}

fn notes_of(state: &State, task: TaskId, extra: Value) -> Result<Value, Refused> {
    let mut args = json!({"task": task.to_string()});
    if let (Some(into), Some(from)) = (args.as_object_mut(), extra.as_object()) {
        into.extend(from.clone());
    }
    answered(state, &reader(), Method::TasksListNotes, &args)
}

fn records_of(state: &State, task: TaskId) -> Value {
    let args = json!({"task": task.to_string()});
    let page = answered(state, &reader(), Method::TasksListRecords, &args).unwrap();
    assert_eq!(page["next"], Value::Null);
    page
}

fn bodies(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["body"]["text"].as_str().unwrap().to_owned())
        .collect()
}

fn item_ids(page: &Value) -> Vec<String> {
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect()
}

fn fake_key() -> String {
    ["gh", "p_", "Zq8WnT3", "xLm5RvB2", "kD9sYc4H", "jF7aPe6U"].concat()
}

fn all_of_it_gone(text: &str) {
    let key = fake_key();
    assert!(!text.contains(&key), "{text}");
    for piece in ["Zq8WnT3", "xLm5RvB2", "kD9sYc4H", "jF7aPe6U"] {
        assert!(!text.contains(piece), "{piece} in {text}");
    }
}

#[test]
fn a_task_of_a_person_is_read_by_a_plugin_holding_both_permissions() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    note(&mut state, mine, "called the landlord");

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(bodies(&page), vec!["called the landlord"]);
    assert_eq!(records_of(&state, mine), json!({"items": [], "next": null}));
}

#[test]
fn a_done_task_is_read() {
    let mut state = seated();
    let done = task(&mut state, "done", None);
    note(&mut state, done, "closing words");
    record_as(&mut state, done, &person(), None, pr("merged one"));
    put(
        &mut state,
        &person(),
        None,
        Op::TaskDone {
            id: done,
            filled: false,
        },
    );

    assert_eq!(
        bodies(&notes_of(&state, done, json!({})).unwrap()),
        vec!["closing words"]
    );
    assert_eq!(
        records_of(&state, done)["items"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn without_either_permission_both_methods_are_denied() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let args = json!({"task": mine.to_string()});
    let only_read = holding(vec![grant("tasks.read", Reach::Everything, None)]);
    let only_journal = holding(vec![grant(PERMISSION, Reach::Everything, None)]);
    let neither = holding(Vec::new());

    for (name, record, lacks) in [
        ("read", &only_read, PERMISSION),
        ("journal", &only_journal, "tasks.read"),
        ("neither", &neither, PERMISSION),
    ] {
        for method in [Method::TasksListRecords, Method::TasksListNotes] {
            // The method's own permission is asked by the bridge; the second one by the journal itself.
            if record.granted.iter().any(|one| one.id == PERMISSION) {
                let fault = super::answered(&state, record, method, &args).unwrap_err();
                assert_eq!(
                    fault,
                    Fault::from(crate::plugin_bridge::lacks::of(record, lacks))
                );
            }
            let planned = crate::plugin_bridge::plan(&state, record, method, &args);
            assert_eq!(
                planned.err(),
                match record.granted.iter().any(|one| one.id == PERMISSION) {
                    true => Some(Refused::Denied),
                    false => Some(crate::plugin_bridge::lacks::of(record, lacks)),
                },
                "{name} {method:?}"
            );
        }
    }
}

#[test]
fn a_task_outside_the_list_of_either_permission_is_denied() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let inside = task(&mut state, "inside", Some(home));
    let args = json!({"task": inside.to_string()});
    let at = |list: ListId| Reach::List(list.to_string());

    for (record, reached) in [
        (reading(at(home), Reach::Everything), true),
        (reading(Reach::Everything, at(home)), true),
        (reading(at(home), at(home)), true),
        (reading(at(work), Reach::Everything), false),
        (reading(Reach::Everything, at(work)), false),
        (reading(at(home), at(work)), false),
        (reading(at(work), at(home)), false),
    ] {
        for method in [Method::TasksListRecords, Method::TasksListNotes] {
            let said = answered(&state, &record, method, &args);
            match reached {
                true => assert!(said.is_ok(), "{method:?}"),
                false => assert_eq!(said, Err(Refused::Missing), "{method:?}"),
            }
        }
    }
}

#[test]
fn a_task_in_no_list_is_denied_to_a_permission_kept_to_one_list() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let loose = task(&mut state, "loose", None);
    let args = json!({"task": loose.to_string()});
    let at = Reach::List(home.to_string());

    for record in [
        reading(at.clone(), Reach::Everything),
        reading(Reach::Everything, at),
    ] {
        assert_eq!(
            answered(&state, &record, Method::TasksListNotes, &args),
            Err(Refused::Missing)
        );
    }
}

#[test]
fn the_list_the_person_chose_narrows_the_journal_alone() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let in_home = task(&mut state, "home", Some(home));
    let in_work = task(&mut state, "work", Some(work));
    let record = holding(vec![
        grant(PERMISSION, Reach::Everything, Some(home.to_string())),
        grant("tasks.read", Reach::Everything, None),
    ]);

    let asked = |id: TaskId| {
        answered(
            &state,
            &record,
            Method::TasksListNotes,
            &json!({"task": id.to_string()}),
        )
    };

    assert!(asked(in_home).is_ok());
    assert_eq!(asked(in_work), Err(Refused::Missing));
}

#[test]
fn a_hidden_dropped_or_unknown_task_is_denied() {
    let mut state = seated();
    let hidden = task(&mut state, "hidden", None);
    let dropped = task(&mut state, "dropped", None);
    put(&mut state, &person(), None, Op::TaskHide { id: hidden });
    put(&mut state, &person(), None, Op::TaskDrop { id: dropped });

    for id in [hidden, dropped, Ulid::generate()] {
        for method in [Method::TasksListRecords, Method::TasksListNotes] {
            let args = json!({"task": id.to_string()});
            assert_eq!(
                answered(&state, &reader(), method, &args),
                Err(Refused::Missing),
                "{id} {method:?}"
            );
        }
    }
}

#[test]
fn a_missing_id_or_one_that_is_no_ulid_is_invalid() {
    let mut state = seated();
    task(&mut state, "pay the rent", None);

    for args in [
        json!({}),
        json!({"task": null}),
        json!({"task": ""}),
        json!({"task": "not-a-ulid"}),
        json!({"task": 5}),
        json!({"task": ["a"]}),
    ] {
        for method in [Method::TasksListRecords, Method::TasksListNotes] {
            assert_eq!(
                answered(&state, &reader(), method, &args),
                Err(Refused::Invalid),
                "{args} {method:?}"
            );
        }
    }
}

#[test]
fn a_method_that_is_not_the_journal_is_unknown_here() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);

    assert_eq!(
        answered(
            &state,
            &reader(),
            Method::TasksGet,
            &json!({"task": mine.to_string()})
        ),
        Err(Refused::Unknown)
    );
}

#[test]
fn a_record_is_given_with_every_field() {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let step = step(&mut state, mine);
    let at = jiff::Timestamp::from_second(1_700_000_000).unwrap();
    let mut d = pr("Add the journal");
    d.step = Some(step);
    d.url = Some("https://github.com/acme/app/pull/7".into());
    d.stage = RecordStage::Merged;
    d.why = Some("it was the last one".into());
    d.repo = Some("acme/app".into());
    d.branch = Some("feat/journal".into());
    d.commit = Some("abc1234".into());
    d.at = Some(at);
    let id = record_as(&mut state, mine, &person(), None, d);

    let cards = records_of(&state, mine);

    assert_eq!(
        cards,
        json!({"next": null, "items": [{
            "id": id.to_string(),
            "kind": "pr",
            "stage": "merged",
            "title": "Add the journal",
            "url": "https://github.com/acme/app/pull/7",
            "repo": "acme/app",
            "branch": "feat/journal",
            "commit": "abc1234",
            "why": "it was the last one",
            "at": at.to_string(),
            "by": "person",
            "via": null,
            "step": step.to_string(),
        }]})
    );
}

#[test]
fn a_pull_request_with_no_url_is_a_branch_and_says_so_by_its_null_url() {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let mut d = pr("feat/journal");
    d.branch = Some("feat/journal".into());
    record_as(&mut state, mine, &person(), None, d);

    let cards = records_of(&state, mine);

    assert_eq!(cards["items"][0]["kind"], "pr");
    assert_eq!(cards["items"][0]["url"], Value::Null);
    assert_eq!(cards["items"][0]["branch"], "feat/journal");
    assert_eq!(cards["items"][0]["step"], Value::Null);
    assert_eq!(cards["items"][0]["why"], Value::Null);
}

#[test]
fn records_come_in_the_order_they_were_filed() {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let mut filed = Vec::new();
    for title in ["first", "second", "third"] {
        let id = record_as(&mut state, mine, &person(), None, pr(title));
        filed.push((id.to_string(), title.to_owned()));
    }
    let issue = RecordAdd::new(
        Ulid::generate(),
        RecordKind::Issue,
        "fourth",
        RecordStage::Open,
    );
    let last = record_as(&mut state, mine, &person(), None, issue);
    filed.push((last.to_string(), "fourth".to_owned()));

    let cards = records_of(&state, mine);

    let seen: Vec<(String, String)> = cards["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["id"].as_str().unwrap().to_owned(),
                one["title"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(seen, filed);
}

#[test]
fn notes_come_newest_first_with_their_step_and_no_blank_ones() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let step = step(&mut state, mine);
    note(&mut state, mine, "one");
    note(&mut state, mine, "   \n");
    let mut add = LogAdd::new(Ulid::generate(), "two");
    add.step = Some(step);
    let two = note_as(&mut state, mine, &person(), None, add);
    note(&mut state, mine, "");
    note(&mut state, mine, "three");

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(bodies(&page), vec!["three", "two", "one"]);
    assert_eq!(page["next"], Value::Null);
    let by_id = |id: &LogId| {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|one| one["id"] == id.to_string())
            .unwrap()
            .clone()
    };
    assert_eq!(by_id(&two)["step"], step.to_string());
    assert_eq!(page["items"][0]["step"], Value::Null);
}

#[test]
fn a_task_with_no_notes_gives_an_empty_page() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(page, json!({"items": [], "next": null}));
}

fn task_with_notes(state: &mut State, count: usize) -> (TaskId, Vec<String>) {
    let mine = task(state, "long", None);
    let ids: Vec<String> = (0..count)
        .map(|at| note(state, mine, &format!("note {at}")).to_string())
        .collect();
    (mine, ids)
}

#[test]
fn exactly_fifty_notes_are_one_page_with_no_next() {
    let mut state = seated();
    let (mine, ids) = task_with_notes(&mut state, 50);

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(page["items"].as_array().unwrap().len(), 50);
    assert_eq!(page["next"], Value::Null);
    let mut newest_first = ids;
    newest_first.reverse();
    assert_eq!(item_ids(&page), newest_first);
}

#[test]
fn fifty_one_and_a_hundred_twenty_notes_page_through_after_until_next_is_null() {
    for (count, pages) in [
        (51, vec![50, 1]),
        (120, vec![50, 50, 20]),
        (100, vec![50, 50]),
    ] {
        let mut state = seated();
        let (mine, ids) = task_with_notes(&mut state, count);
        let mut seen: Vec<String> = Vec::new();
        let mut sizes = Vec::new();
        let mut after: Option<String> = None;

        loop {
            let extra = match &after {
                Some(id) => json!({"after": id}),
                None => json!({}),
            };
            let page = notes_of(&state, mine, extra).unwrap();
            sizes.push(page["items"].as_array().unwrap().len());
            seen.extend(item_ids(&page));
            match page["next"].as_str() {
                Some(next) => after = Some(next.to_owned()),
                None => break,
            }
        }

        let mut newest_first = ids;
        newest_first.reverse();
        assert_eq!(sizes, pages, "{count}");
        assert_eq!(seen, newest_first, "{count}: a repeat or a gap");
    }
}

#[test]
fn an_after_that_names_no_note_or_is_no_ulid_is_invalid() {
    let mut state = seated();
    let (mine, _) = task_with_notes(&mut state, 3);
    let other = task(&mut state, "other", None);
    let elsewhere = note(&mut state, other, "elsewhere");
    let blank = note(&mut state, mine, "  ");

    for after in [
        json!(Ulid::generate().to_string()),
        json!(elsewhere.to_string()),
        json!(blank.to_string()),
        json!("not-a-ulid"),
        json!(""),
        json!(7),
    ] {
        assert_eq!(
            notes_of(&state, mine, json!({"after": after})),
            Err(Refused::Invalid),
            "{after}"
        );
    }
}

#[test]
fn an_after_on_the_oldest_note_gives_an_empty_page_with_no_next() {
    let mut state = seated();
    let (mine, ids) = task_with_notes(&mut state, 3);

    let page = notes_of(&state, mine, json!({"after": ids[0]})).unwrap();

    assert_eq!(page, json!({"items": [], "next": null}));
}

#[test]
fn a_note_past_ten_thousand_characters_is_cut_and_says_so() {
    let mut state = seated();
    let mine = task(&mut state, "long", None);
    note(&mut state, mine, &"é".repeat(10_000));
    note(&mut state, mine, &"é".repeat(10_001));

    let page = notes_of(&state, mine, json!({})).unwrap();

    let long = &page["items"][0]["body"];
    assert_eq!(long["cut"], true);
    assert_eq!(long["text"].as_str().unwrap().chars().count(), 10_000);
    let whole = &page["items"][1]["body"];
    assert_eq!(whole["cut"], false);
    assert_eq!(whole["text"].as_str().unwrap().chars().count(), 10_000);
}

#[test]
fn a_note_that_replaces_another_is_named_by_the_one_it_replaces() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let old = note(&mut state, mine, "wrong");
    let mut add = LogAdd::new(Ulid::generate(), "right");
    add.replaces = Some(old);
    let new = note_as(&mut state, mine, &person(), None, add);

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(page["items"][0]["id"], new.to_string());
    assert_eq!(page["items"][0]["replacedBy"], Value::Null);
    assert_eq!(page["items"][1]["id"], old.to_string());
    assert_eq!(page["items"][1]["replacedBy"], new.to_string());
}

#[test]
fn the_person_is_told_by_person_with_no_client_even_with_a_via() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let add = LogAdd::new(Ulid::generate(), "by hand");
    note_as(&mut state, mine, &person(), Some("claude-code"), add);
    record_as(
        &mut state,
        mine,
        &person(),
        Some("claude-code"),
        pr("by hand"),
    );

    let page = notes_of(&state, mine, json!({})).unwrap();
    let cards = records_of(&state, mine);

    assert_eq!(page["items"][0]["by"], "person");
    assert_eq!(page["items"][0]["via"], Value::Null);
    assert_eq!(cards["items"][0]["by"], "person");
    assert_eq!(cards["items"][0]["via"], Value::Null);
}

#[test]
fn an_assistant_is_told_by_agent_with_the_client_it_spoke_through() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let add = LogAdd::new(Ulid::generate(), "from claude");
    note_as(&mut state, mine, &agent(), Some("claude-code"), add);
    record_as(
        &mut state,
        mine,
        &agent(),
        Some("claude-code"),
        pr("from claude"),
    );

    let page = notes_of(&state, mine, json!({})).unwrap();
    let cards = records_of(&state, mine);

    assert_eq!(page["items"][0]["by"], "agent");
    assert_eq!(page["items"][0]["via"], "Claude Code");
    assert_eq!(cards["items"][0]["by"], "agent");
    assert_eq!(cards["items"][0]["via"], "Claude Code");
}

#[test]
fn an_assistant_with_no_via_has_no_client() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let add = LogAdd::new(Ulid::generate(), "from somewhere");
    note_as(&mut state, mine, &agent(), None, add);
    record_as(&mut state, mine, &agent(), None, pr("from somewhere"));

    let page = notes_of(&state, mine, json!({})).unwrap();
    let cards = records_of(&state, mine);

    assert_eq!(page["items"][0]["by"], "agent");
    assert_eq!(page["items"][0]["via"], Value::Null);
    assert_eq!(cards["items"][0]["by"], "agent");
    assert_eq!(cards["items"][0]["via"], Value::Null);
}

#[test]
fn a_plugin_is_told_by_plugin_with_its_own_id_as_client() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let via = through_plugin("kanban-board");
    let add = LogAdd::new(Ulid::generate(), "from a plugin");
    note_as(&mut state, mine, &agent(), Some(&via), add);
    record_as(&mut state, mine, &agent(), Some(&via), pr("from a plugin"));

    let page = notes_of(&state, mine, json!({})).unwrap();
    let cards = records_of(&state, mine);

    assert_eq!(page["items"][0]["by"], "plugin");
    assert_eq!(page["items"][0]["via"], "kanban-board");
    assert_eq!(cards["items"][0]["by"], "plugin");
    assert_eq!(cards["items"][0]["via"], "kanban-board");
}

#[test]
fn a_via_that_only_looks_like_a_plugin_from_a_person_is_still_the_person() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let via = through_plugin("kanban-board");
    let add = LogAdd::new(Ulid::generate(), "typed by hand");
    note_as(&mut state, mine, &person(), Some(&via), add);

    let page = notes_of(&state, mine, json!({})).unwrap();

    assert_eq!(page["items"][0]["by"], "person");
    assert_eq!(page["items"][0]["via"], Value::Null);
}

#[test]
fn no_answer_holds_the_id_of_a_device() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let via = through_plugin("kanban-board");
    for (who, via) in [
        (person(), None),
        (agent(), None),
        (agent(), Some("claude-code")),
        (agent(), Some(via.as_str())),
        (person(), Some("claude-code")),
    ] {
        let add = LogAdd::new(Ulid::generate(), "a note");
        note_as(&mut state, mine, &who, via, add);
        record_as(&mut state, mine, &who, via, pr("a record"));
    }

    let page = notes_of(&state, mine, json!({})).unwrap().to_string();
    let cards = records_of(&state, mine).to_string();

    for said in [page, cards] {
        assert!(!said.contains("dev_agent"), "{said}");
        assert!(!said.contains("dev_laptop"), "{said}");
        assert!(!said.contains("dev_"), "{said}");
    }
}

#[test]
fn a_key_in_a_note_comes_out_cut() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let key = fake_key();
    note(&mut state, mine, &format!("the token is {key} ok"));

    let page = notes_of(&state, mine, json!({})).unwrap();

    let text = bodies(&page).remove(0);
    all_of_it_gone(&text);
    assert!(text.starts_with("the token is "), "{text}");
}

#[test]
fn a_key_in_a_record_title_why_and_link_comes_out_cut() {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let key = fake_key();
    let mut d = pr(&format!("fix with {key}"));
    d.why = Some(format!("because {key}"));
    d.url = Some(format!("https://github.com/acme/app/pull/7?token={key}"));
    d.repo = Some(format!("acme/{key}"));
    d.branch = Some(format!("feat/{key}"));
    record_as(&mut state, mine, &person(), None, d);

    let cards = records_of(&state, mine);

    all_of_it_gone(&cards.to_string());
    assert_eq!(cards["items"][0]["kind"], "pr");
}

#[test]
fn a_key_straddling_the_ten_thousandth_character_leaves_no_part_of_it() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let key = fake_key();
    for before in [9_990, 9_996, 9_999, 10_000] {
        note(&mut state, mine, &format!("{} {key}", "a".repeat(before)));
    }

    let page = notes_of(&state, mine, json!({})).unwrap();

    for one in page["items"].as_array().unwrap() {
        let text = one["body"]["text"].as_str().unwrap();
        all_of_it_gone(text);
        assert!(!text.contains("ghp_"), "{text}");
        assert!(text.chars().count() <= 10_000);
    }
}

#[test]
fn a_link_to_a_hidden_task_in_a_note_loses_its_title() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let shown = task(&mut state, "Visible title", None);
    let hidden = task(&mut state, "Surprise gift", None);
    put(&mut state, &person(), None, Op::TaskHide { id: hidden });
    note(
        &mut state,
        mine,
        &format!(
            "see [Surprise gift](tisty:task/{hidden}) and [Visible title](tisty:task/{shown})"
        ),
    );

    let page = notes_of(&state, mine, json!({})).unwrap();

    let text = bodies(&page).remove(0);
    assert!(!text.contains("Surprise"), "{text}");
    assert!(text.contains("a task out of sight"), "{text}");
    assert!(text.contains("[Visible title]"), "{text}");
}

#[test]
fn a_link_to_a_hidden_task_in_a_record_loses_its_title() {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let hidden = task(&mut state, "Surprise gift", None);
    put(&mut state, &person(), None, Op::TaskHide { id: hidden });
    let mut d = pr("done");
    d.why = Some(format!("for [Surprise gift](tisty:task/{hidden})"));
    record_as(&mut state, mine, &person(), None, d);

    let cards = records_of(&state, mine);

    let why = cards["items"][0]["why"].as_str().unwrap();
    assert!(!why.contains("Surprise"), "{why}");
    assert!(why.contains("a task out of sight"), "{why}");
}

fn pem(mark: &str) -> String {
    ["-----", mark, " ", "RSA PRIV", "ATE KEY", "-----"].concat()
}

fn open_pem(body: &[&str]) -> String {
    let mut lines = vec![pem("BEGIN")];
    lines.extend(body.iter().map(|one| one.repeat(4)));
    lines.join("\n")
}

fn whole_pem(body: &[&str]) -> String {
    format!("{}\n{}", open_pem(body), pem("END"))
}

fn told_in_a_note(text: &str) -> String {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    note(&mut state, mine, text);
    bodies(&notes_of(&state, mine, json!({})).unwrap()).remove(0)
}

fn told_in_a_why(text: &str) -> String {
    let mut state = seated();
    let mine = task(&mut state, "ship it", None);
    let mut d = pr("done");
    d.why = Some(text.to_owned());
    record_as(&mut state, mine, &person(), None, d);
    records_of(&state, mine)["items"][0]["why"]
        .as_str()
        .unwrap()
        .to_owned()
}

#[test]
fn a_key_clipped_before_its_end_leaves_none_of_its_lines_in_a_note_or_a_why() {
    let text = format!(
        "my notes\nbefore it\n{}",
        open_pem(&["MIIEowIBAAKCAQEA1", "Zq8WnT3xLm5RvB2k"])
    );

    for told in [told_in_a_note(&text), told_in_a_why(&text)] {
        assert_eq!(told, "my notes\nbefore it\n[private key removed]\n");
        assert!(!told.contains("MIIE"), "{told}");
        assert!(!told.contains("PRIVATE"), "{told}");
    }
}

#[test]
fn a_whole_key_is_removed_and_the_words_after_it_stay() {
    let text = format!(
        "before\n{}\nafter it",
        whole_pem(&["MIIEowIBAAKCAQEA1", "Zq8WnT3xLm5RvB2k"])
    );

    for told in [told_in_a_note(&text), told_in_a_why(&text)] {
        assert!(told.contains("before"), "{told}");
        assert!(told.contains("after it"), "{told}");
        assert!(told.contains("[private key removed]"), "{told}");
        assert!(!told.contains("MIIE"), "{told}");
        assert!(!told.contains("PRIVATE"), "{told}");
    }
}

#[test]
fn a_closed_key_followed_by_an_open_one_leaves_neither() {
    let text = format!(
        "first\n{}\nbetween\n{}",
        whole_pem(&["MIIEowIBAAKCAQEA1"]),
        open_pem(&["Zq8WnT3xLm5RvB2k"])
    );

    for told in [told_in_a_note(&text), told_in_a_why(&text)] {
        assert!(told.contains("first"), "{told}");
        assert!(told.contains("between"), "{told}");
        assert!(told.contains("[private key removed]"), "{told}");
        assert!(!told.contains("MIIE"), "{told}");
        assert!(!told.contains("Zq8W"), "{told}");
        assert!(!told.contains("PRIVATE"), "{told}");
    }
}

#[test]
fn a_note_with_no_key_is_told_as_written_with_its_crlf_and_trailing_blank_line() {
    for text in [
        "line one\r\nline two\r\n\r\n",
        "line one\nline two\n\n",
        "a -----BEGIN of a story",
    ] {
        assert_eq!(told_in_a_note(text), text);
    }
}

#[test]
fn an_assistant_that_has_left_still_signs_its_notes_and_records_as_before() {
    let mut state = seated();
    let mine = task(&mut state, "pay the rent", None);
    let via = through_plugin("kanban-board");
    for via in [Some("claude-code"), Some(via.as_str())] {
        let add = LogAdd::new(Ulid::generate(), "from the assistant");
        note_as(&mut state, mine, &agent(), via, add);
        record_as(&mut state, mine, &agent(), via, pr("from the assistant"));
    }
    put(&mut state, &person(), None, Op::DeviceRemove { d: agent() });
    assert!(!state.agents.contains(&agent()));

    let page = notes_of(&state, mine, json!({})).unwrap();
    let cards = records_of(&state, mine);

    for told in [&page["items"], &cards["items"]] {
        let (newest, oldest) = match told[0]["via"] == "kanban-board" {
            true => (&told[0], &told[1]),
            false => (&told[1], &told[0]),
        };
        assert_eq!(newest["by"], "plugin");
        assert_eq!(oldest["by"], "agent");
        assert_eq!(oldest["via"], "Claude Code");
    }
}

#[test]
fn an_after_that_is_no_note_of_the_task_names_after() {
    let mut state = seated();
    let (mine, _) = task_with_notes(&mut state, 2);
    let other = task(&mut state, "other", None);
    let elsewhere = note(&mut state, other, "elsewhere");

    for after in [
        json!(elsewhere.to_string()),
        json!(Ulid::generate().to_string()),
        json!("not-a-ulid"),
        Value::Null,
    ] {
        let args = json!({"task": mine.to_string(), "after": after});
        assert_eq!(
            super::answered(&state, &reader(), Method::TasksListNotes, &args),
            Err(Fault::invalid("after")),
            "{after}"
        );
    }
}
