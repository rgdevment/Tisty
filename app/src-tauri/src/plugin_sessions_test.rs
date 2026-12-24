use serde_json::json;
use tisty_core::Op;
use tisty_core::agent::through_plugin;
use tisty_core::api::tasks::seats::{Lead, Seat, led, standing};
use tisty_core::event::{DeviceId, DeviceKind, Event, ListAdd, LogAdd, RecordAdd, TaskAdd};
use tisty_core::model::{ListId, RecordKind, RecordStage};
use tisty_core::{Paths, State};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;
use crate::plugin_bridge::Refused;

fn agent() -> DeviceId {
    DeviceId("dev_agent".into())
}

fn person() -> DeviceId {
    DeviceId("dev_laptop".into())
}

fn at(second: i64) -> Timestamp {
    Timestamp::from_second(1_800_000_000 + second).unwrap()
}

fn put(state: &mut State, who: &DeviceId, via: Option<&str>, second: i64, op: Op) {
    let mut event = Event::new(who.clone(), at(second), op);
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
    put(&mut state, &agent(), None, 0, join);
    state
}

fn list(state: &mut State, name: &str) -> ListId {
    let id = Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: "a0".into(),
        color: None,
    };
    put(state, &person(), None, 0, Op::ListAdd { id, d });
    id
}

fn task(state: &mut State, list: Option<ListId>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new("pay the rent", "a0");
    d.list = list;
    put(state, &person(), None, 0, Op::TaskAdd { id, d });
    id
}

fn wrote_note(state: &mut State, task: TaskId, who: &DeviceId, via: Option<&str>, second: i64) {
    let add = LogAdd::new(Ulid::generate(), "a note");
    put(state, who, via, second, Op::TaskLog { id: task, d: add });
}

fn wrote_record(state: &mut State, task: TaskId, who: &DeviceId, via: Option<&str>, second: i64) {
    let d = RecordAdd::new(
        Ulid::generate(),
        RecordKind::Pr,
        "a record",
        RecordStage::Open,
    );
    put(state, who, via, second, Op::TaskRecord { id: task, d });
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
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
        declared: granted.clone(),
        granted,
        guides: std::collections::BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
        sealed_by: None,
    }
}

fn reader() -> Installed {
    holding(vec![
        grant("agents.sessions", Reach::Everything),
        grant("tasks.read", Reach::Everything),
    ])
}

fn args(task: TaskId) -> Value {
    json!({"task": task.to_string()})
}

fn clients_of(state: &State, task: TaskId) -> Value {
    let asked = asked(state, &reader(), &args(task)).unwrap();
    serde_json::to_value(told(asked, None)).unwrap()["items"].clone()
}

fn client_named<'a>(clients: &'a Value, name: &str) -> &'a Value {
    clients
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["name"] == name)
        .unwrap_or_else(|| panic!("no client {name} in {clients}"))
}

#[test]
fn without_either_permission_the_task_is_denied() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let only_read = holding(vec![grant("tasks.read", Reach::Everything)]);
    let only_sessions = holding(vec![grant("agents.sessions", Reach::Everything)]);

    for record in [only_read, only_sessions, holding(Vec::new())] {
        let method = tisty_plugin::bridge::Method::AgentsListSessions;
        let planned = crate::plugin_bridge::plan(&state, &record, method, &args(mine));
        let lacks = match record.granted.first() {
            Some(one) if one.id == "agents.sessions" => "tasks.read",
            _ => "agents.sessions",
        };
        let told = match lacks {
            "tasks.read" => Refused::Denied,
            _ => crate::plugin_bridge::lacks::of(&record, lacks),
        };
        assert_eq!(planned.err(), Some(told), "{:?}", record.granted);
        if lacks == "tasks.read" {
            assert_eq!(
                asked(&state, &record, &args(mine)).err(),
                Some(crate::plugin_bridge::lacks::of(&record, lacks).into())
            );
        }
    }
}

#[test]
fn a_task_outside_the_list_of_tasks_read_is_denied() {
    let mut state = seated();
    let home = list(&mut state, "Home");
    let work = list(&mut state, "Work");
    let inside = task(&mut state, Some(home));
    let kept_to = |list: ListId| {
        holding(vec![
            grant("agents.sessions", Reach::Everything),
            grant("tasks.read", Reach::List(list.to_string())),
        ])
    };

    assert!(asked(&state, &kept_to(home), &args(inside)).is_ok());
    assert_eq!(
        asked(&state, &kept_to(work), &args(inside)),
        Err(Refused::Missing.into())
    );
}

#[test]
fn a_hidden_dropped_or_unknown_task_is_denied() {
    let mut state = seated();
    let hidden = task(&mut state, None);
    let dropped = task(&mut state, None);
    put(&mut state, &person(), None, 0, Op::TaskHide { id: hidden });
    put(&mut state, &person(), None, 0, Op::TaskDrop { id: dropped });

    for id in [hidden, dropped, Ulid::generate()] {
        assert_eq!(
            asked(&state, &reader(), &args(id)),
            Err(Refused::Missing.into()),
            "{id}"
        );
    }
}

#[test]
fn a_missing_task_or_one_that_is_no_ulid_is_invalid() {
    let state = seated();

    for (said, field) in [
        (json!({}), "task"),
        (json!({"task": null}), "task"),
        (json!({"task": "not-a-ulid"}), "task"),
        (json!({"task": 5}), "task"),
        (json!({"id": Ulid::generate().to_string()}), "id"),
    ] {
        assert_eq!(
            asked(&state, &reader(), &said),
            Err(Fault::invalid(field)),
            "{said}"
        );
    }
}

#[test]
fn a_done_task_is_read() {
    let mut state = seated();
    let done = task(&mut state, None);
    wrote_note(&mut state, done, &agent(), Some("claude-code"), 5);
    let close = Op::TaskDone {
        id: done,
        filled: false,
    };
    put(&mut state, &person(), None, 6, close);

    let clients = clients_of(&state, done);

    assert_eq!(clients.as_array().unwrap().len(), 1);
}

#[test]
fn no_notes_gives_an_empty_list_of_clients() {
    let mut state = seated();
    let mine = task(&mut state, None);

    assert_eq!(clients_of(&state, mine), json!([]));
}

#[test]
fn a_client_is_told_with_its_first_and_last_time_and_its_notes_and_records() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 30);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 10);
    wrote_record(&mut state, mine, &agent(), Some("claude-code"), 50);

    let clients = clients_of(&state, mine);

    assert_eq!(
        clients,
        json!([{
            "name": "Claude Code",
            "firstAt": at(10).to_string(),
            "lastAt": at(50).to_string(),
            "notes": 2,
            "records": 1,
        }])
    );
}

#[test]
fn two_clients_are_told_apart() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 10);
    wrote_note(&mut state, mine, &agent(), Some("codex"), 20);
    wrote_record(&mut state, mine, &agent(), Some("codex"), 25);

    let clients = clients_of(&state, mine);

    assert_eq!(clients.as_array().unwrap().len(), 2);
    assert_eq!(client_named(&clients, "Claude Code")["notes"], 1);
    assert_eq!(client_named(&clients, "Claude Code")["records"], 0);
    assert_eq!(client_named(&clients, "Codex")["notes"], 1);
    assert_eq!(client_named(&clients, "Codex")["records"], 1);
}

#[test]
fn a_client_whose_version_differs_in_the_via_is_one_client() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code/1.2"), 10);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 20);
    wrote_record(&mut state, mine, &agent(), Some("claude-code/2.0"), 30);

    let clients = clients_of(&state, mine);

    assert_eq!(clients.as_array().unwrap().len(), 1, "{clients}");
    assert_eq!(clients[0]["notes"], 2);
    assert_eq!(clients[0]["records"], 1);
}

#[test]
fn an_assistant_with_no_via_is_a_null_client() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), None, 10);
    wrote_record(&mut state, mine, &agent(), None, 20);

    let clients = clients_of(&state, mine);

    assert_eq!(clients.as_array().unwrap().len(), 1);
    assert_eq!(clients[0]["name"], Value::Null);
    assert_eq!(clients[0]["notes"], 1);
    assert_eq!(clients[0]["records"], 1);
}

#[test]
fn the_person_and_a_plugin_are_never_counted() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let via = through_plugin("kanban-board");
    wrote_note(&mut state, mine, &person(), None, 10);
    wrote_note(&mut state, mine, &person(), Some("claude-code"), 11);
    wrote_record(&mut state, mine, &person(), Some("claude-code"), 12);
    wrote_note(&mut state, mine, &agent(), Some(&via), 13);
    wrote_record(&mut state, mine, &agent(), Some(&via), 14);

    assert_eq!(clients_of(&state, mine), json!([]));
}

#[test]
fn a_blank_note_is_not_counted() {
    let mut state = seated();
    let mine = task(&mut state, None);
    for body in ["", "  \n"] {
        let add = LogAdd::new(Ulid::generate(), body);
        put(
            &mut state,
            &agent(),
            Some("claude-code"),
            10,
            Op::TaskLog { id: mine, d: add },
        );
    }

    assert_eq!(clients_of(&state, mine), json!([]));
}

#[test]
fn a_disconnected_assistant_still_counts() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 10);
    put(
        &mut state,
        &person(),
        None,
        20,
        Op::DeviceRemove { d: agent() },
    );
    assert!(!state.agents.contains(&agent()));

    let clients = clients_of(&state, mine);

    assert_eq!(clients[0]["name"], "Claude Code");
    assert_eq!(clients[0]["notes"], 1);
}

fn told_lead(state: &State, mine: TaskId, cache: &std::path::Path, now: Timestamp) -> Value {
    let asked = asked(state, &reader(), &args(mine)).unwrap();
    serde_json::to_value(told(asked, standing(cache, &mine.to_string(), now))).unwrap()["lead"]
        .clone()
}

fn leading(cache: &std::path::Path, mine: TaskId, seat: &Seat, written: Timestamp) {
    let lead = Lead {
        seat: seat.id().to_owned(),
        parent: Some(4242),
        at: written,
    };
    led(cache, &mine.to_string(), &lead);
}

#[test]
fn with_no_lead_written_the_lead_is_null() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let cache = tempfile::tempdir().unwrap();

    assert_eq!(told_lead(&state, mine, cache.path(), at(0)), Value::Null);
}

#[test]
fn a_held_seat_that_led_just_now_is_open_and_leading() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    leading(cache.path(), mine, &seat, at(0));

    let lead = told_lead(&state, mine, cache.path(), at(0));

    assert_eq!(
        lead,
        json!({"at": at(0).to_string(), "open": true, "leading": true})
    );
}

#[test]
fn a_held_seat_that_led_an_hour_ago_is_open_and_not_leading() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    leading(cache.path(), mine, &seat, at(0));

    let lead = told_lead(&state, mine, cache.path(), at(60 * 60));
    let almost = told_lead(&state, mine, cache.path(), at(60 * 60 - 1));

    assert_eq!(lead["open"], true);
    assert_eq!(lead["leading"], false);
    assert_eq!(almost["leading"], true);
}

#[test]
fn a_dropped_seat_is_neither_open_nor_leading() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    leading(cache.path(), mine, &seat, at(0));
    drop(seat);

    let lead = told_lead(&state, mine, cache.path(), at(0));

    assert_eq!(lead["open"], false);
    assert_eq!(lead["leading"], false);
    assert_eq!(lead["at"], at(0).to_string());
}

#[test]
fn a_broken_lead_file_is_a_null_lead() {
    let mut state = seated();
    let mine = task(&mut state, None);
    let cache = tempfile::tempdir().unwrap();
    let leads = cache.path().join("leads");
    std::fs::create_dir_all(&leads).unwrap();
    for broken in ["", "not a lead", "00ff00ff00ff00ff notatime", "zz 5"] {
        std::fs::write(leads.join(mine.to_string()), broken).unwrap();

        assert_eq!(
            told_lead(&state, mine, cache.path(), at(0)),
            Value::Null,
            "{broken:?}"
        );
    }
}

#[test]
fn no_answer_holds_the_seat_the_process_or_a_device() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 10);
    wrote_record(&mut state, mine, &agent(), Some("claude-code"), 11);
    let cache = tempfile::tempdir().unwrap();
    let seat = Seat::take(cache.path()).unwrap();
    leading(cache.path(), mine, &seat, at(0));
    let asked = asked(&state, &reader(), &args(mine)).unwrap();

    let said = serde_json::to_value(told(
        asked,
        standing(cache.path(), &mine.to_string(), at(0)),
    ))
    .unwrap()
    .to_string();

    assert!(!said.contains(seat.id()), "{said}");
    assert!(!said.contains("4242"), "{said}");
    assert!(!said.contains("dev_"), "{said}");
    assert!(!said.contains("seat"), "{said}");
    assert!(!said.contains("parent"), "{said}");
}

#[test]
fn the_bridge_finishes_the_call_with_the_lead_of_this_computer() {
    let mut state = seated();
    let mine = task(&mut state, None);
    wrote_note(&mut state, mine, &agent(), Some("claude-code"), 10);
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    std::fs::create_dir_all(paths.cache()).unwrap();
    let seat = Seat::take(paths.cache()).unwrap();
    leading(paths.cache(), mine, &seat, Timestamp::now());
    let asked = asked(&state, &reader(), &args(mine)).unwrap();

    let said = crate::plugin_bridge::finish_until(
        crate::plugin_bridge::Planned::Sessions(asked),
        &paths,
        None,
        &|| false,
    )
    .unwrap();

    assert_eq!(said["lead"]["open"], true);
    assert_eq!(said["lead"]["leading"], true);
    assert_eq!(said["items"][0]["name"], "Claude Code");
    assert_eq!(said["next"], Value::Null);
    assert!(!said.to_string().contains(seat.id()));
}
