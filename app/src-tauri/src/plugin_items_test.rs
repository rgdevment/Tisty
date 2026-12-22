use std::collections::BTreeMap;

use serde_json::json;
use tisty_core::Op;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, ListAdd, TaskAdd};
use tisty_plugin::manifest::Reach;
use tisty_plugin::package::Package;
use tisty_plugin::record::{Grant, PACKAGES};
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;

const ALL: [&str; 3] = ["ui.commands", "ui.views", "ui.bars"];

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn holding(id: &str, granted: Vec<Grant>) -> Installed {
    Installed {
        id: id.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
        sealed_by: None,
    }
}

fn given(id: &str, permissions: &[&str]) -> Installed {
    let every = |one: &&str| grant(one, Reach::Everything);
    holding(id, permissions.iter().map(every).collect())
}

fn installed(cache: &Path, id: &str) -> Installed {
    let asked = ALL.map(|one| json!({ "id": one, "why": "It needs it.", "required": true }));
    let manifest = json!({
        "id": id, "name": "Kanban", "version": "1.0.0", "api": "1.0.0", "description": "A board.",
        "author": { "name": "Ana", "url": "https://example.com" },
        "repository": "https://example.com/kanban", "license": "MIT", "tisty": ">=1.0.0",
        "platforms": ["windows", "macos", "linux"], "permissions": asked,
        "contributes": {
            "commands": [{ "id": "go", "title": "Go" }],
            "views": [{ "id": "board", "title": "Board", "icon": "kanban", "entry": "board.html" }],
            "bars": [
                { "id": "send", "title": "Send", "where": "doc", "command": "go", "reason": "No board is open" },
                { "id": "plain", "title": "Plain", "where": "doc", "command": "go" },
            ],
        },
    });
    let files = BTreeMap::from([
        (
            "manifest.json".to_owned(),
            manifest.to_string().into_bytes(),
        ),
        ("board.html".to_owned(), b"<p>board</p>".to_vec()),
        ("index.html".to_owned(), b"<p>main</p>".to_vec()),
    ]);
    let folder = cache.join(PACKAGES).join(id);
    std::fs::create_dir_all(&folder).unwrap();
    for (name, bytes) in &files {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    Installed {
        print: Package::from_contents(files).unwrap().print(),
        ..given(id, &ALL)
    }
}

struct Room {
    cache: tempfile::TempDir,
    record: Installed,
    approved: Approved,
    items: Items,
}

fn room() -> Room {
    let cache = tempfile::tempdir().unwrap();
    let record = installed(cache.path(), "kanban");
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    Room {
        cache,
        record,
        approved,
        items: Items::default(),
    }
}

impl Room {
    fn set(&self, items: Value) -> Result<(), Fault> {
        self.set_at(items, Instant::now())
    }

    fn set_at(&self, items: Value, now: Instant) -> Result<(), Fault> {
        let args = json!({ "items": items });
        set(
            &self.items,
            self.cache.path(),
            &self.record,
            &args,
            now,
            &|| false,
        )
    }

    fn shown(&self) -> Value {
        serde_json::to_value(self.items.standing(&self.approved)).unwrap()
    }
}

#[test]
fn a_plugin_changes_its_own_entries_and_what_it_leaves_out_stays() {
    let room = room();
    room.set(json!([
        { "kind": "view", "id": "board", "count": 3 },
        { "kind": "bar", "id": "send", "disabled": true, "active": true },
    ]))
    .unwrap();
    room.set(json!([{ "kind": "bar", "id": "send", "disabled": false }]))
        .unwrap();
    assert_eq!(
        room.shown(),
        json!([
            { "plugin": "kanban", "kind": "view", "id": "board", "hidden": false, "disabled": false, "active": false, "count": 3 },
            { "plugin": "kanban", "kind": "bar", "id": "send", "hidden": false, "disabled": false, "active": true, "count": 0 },
        ])
    );
    room.set(json!([
        { "kind": "view", "id": "board", "count": null },
        { "kind": "bar", "id": "send", "active": false },
    ]))
    .unwrap();
    assert_eq!(room.shown(), json!([]));
}

#[test]
fn an_entry_its_manifest_does_not_declare_is_missing_and_nothing_changes() {
    let room = room();
    for (kind, id) in [("view", "other"), ("bar", "board"), ("view", "send")] {
        let said = room.set(json!([
            { "kind": "bar", "id": "plain", "hidden": true },
            { "kind": kind, "id": id, "hidden": true },
        ]));
        assert_eq!(said, Err(Refused::Missing.into()), "{kind} {id}");
    }
    assert_eq!(room.shown(), json!([]));
}

#[test]
fn a_change_the_entry_does_not_take_is_invalid_and_names_the_field() {
    let room = room();
    for items in [
        json!([{ "kind": "view", "id": "board", "disabled": true }]),
        json!([{ "kind": "view", "id": "board", "active": false }]),
        json!([{ "kind": "bar", "id": "plain", "disabled": true }]),
        json!([{ "kind": "bar", "id": "send", "count": 10_000 }]),
        json!([{ "kind": "bar", "id": "send" }, { "kind": "bar", "id": "send" }]),
        json!([{ "kind": "bar", "id": "send", "title": "Mine" }]),
        json!([{ "kind": "bar", "id": "send", "count": -1 }]),
        json!([{ "kind": "menu", "id": "send" }]),
        json!([{ "kind": "bar", "id": "send", "hidden": null }]),
        json!(vec![json!({ "kind": "bar", "id": "send" }); 26]),
    ] {
        let said = room.set(items.clone()).unwrap_err();
        assert_eq!(said.why, Refused::Invalid, "{items}");
        assert_eq!(said.data, Some(json!({ "field": "items" })), "{items}");
    }
    room.set(json!([{ "kind": "bar", "id": "plain", "disabled": false, "count": 9_999 }]))
        .unwrap();
}

#[test]
fn each_kind_of_entry_needs_its_own_permission() {
    let mut room = room();
    let bar = json!([{ "kind": "bar", "id": "send", "hidden": true }]);
    let view = json!([{ "kind": "view", "id": "board", "hidden": true }]);
    let print = room.record.print.clone();
    for (held, opens, shut) in [
        (&["ui.views"][..], &view, &bar),
        (&["ui.bars", "ui.commands"][..], &bar, &view),
    ] {
        room.record = Installed {
            print: print.clone(),
            ..given("kanban", held)
        };
        assert_eq!(room.set(opens.clone()), Ok(()), "{held:?}");
        assert_eq!(
            room.set(shut.clone()),
            Err(Refused::Denied.into()),
            "{held:?}"
        );
    }
    room.record = Installed {
        print,
        ..given("kanban", &["ui.bars"])
    };
    assert_eq!(room.set(bar), Err(Refused::Denied.into()));
}

#[test]
fn it_is_held_to_a_pace_and_a_plugin_never_spends_anothers() {
    let room = room();
    let start = Instant::now();
    let one = json!([{ "kind": "view", "id": "board", "count": 1 }]);
    for _ in 0..MOST_AT_A_TIME {
        room.set_at(one.clone(), start).unwrap();
    }
    assert_eq!(
        room.set_at(one.clone(), start + A_WHILE - Duration::from_millis(1)),
        Err(Refused::Busy.into())
    );
    let other = given("weather", &ALL);
    assert_eq!(room.items.paced(&other, start), Ok(()));
    assert_eq!(room.set_at(one, start + A_WHILE), Ok(()));
}

#[test]
fn what_it_said_goes_with_it_and_with_the_version_that_said_it() {
    let room = room();
    let hidden = json!([{ "kind": "view", "id": "board", "hidden": true }]);
    room.set(hidden.clone()).unwrap();
    room.approved.close("kanban");
    assert_eq!(room.shown(), json!([]));
    room.approved.open(room.record.clone());
    assert_eq!(room.shown(), json!([]));

    room.set(hidden).unwrap();
    room.approved.open(Installed {
        print: "another".to_owned(),
        ..room.record.clone()
    });
    assert_eq!(room.shown(), json!([]));
}

#[test]
fn a_call_stopped_meanwhile_changes_nothing() {
    let room = room();
    let args = json!({ "items": [{ "kind": "view", "id": "board", "hidden": true }] });
    let cache = room.cache.path();
    let said = set(
        &room.items,
        cache,
        &room.record,
        &args,
        Instant::now(),
        &|| true,
    );
    assert_eq!(said, Err(Refused::Cancelled.into()));
    assert_eq!(room.shown(), json!([]));
}

#[test]
fn whether_a_call_still_stands_is_asked_while_nothing_else_can_forget() {
    let room = room();
    let args = json!({ "items": [{ "kind": "view", "id": "board", "hidden": true }] });
    let held = std::cell::Cell::new(false);
    let stands = || {
        held.set(room.items.0.try_lock().is_err());
        false
    };
    let cache = room.cache.path();
    set(
        &room.items,
        cache,
        &room.record,
        &args,
        Instant::now(),
        &stands,
    )
    .unwrap();
    assert!(held.get());
}

#[test]
fn a_page_that_starts_again_finds_its_entries_as_declared_and_its_pace_as_it_was() {
    let room = room();
    let start = Instant::now();
    let off = json!([{ "kind": "bar", "id": "send", "disabled": true }]);
    for _ in 0..MOST_AT_A_TIME {
        room.set_at(off.clone(), start).unwrap();
    }
    room.items.forget("kanban");
    assert_eq!(room.shown(), json!([]));
    assert_eq!(room.set_at(off, start), Err(Refused::Busy.into()));
}

fn apply(state: &mut State, op: Op) {
    let when = "2026-12-01T00:00:00Z".parse().unwrap();
    state.apply(&Event::new(DeviceId("dev_a".into()), when, op));
}

fn folder(state: &mut State) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: "Work".into(),
        order: "a0".into(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn doc(state: &mut State, file: &str, folder: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let d = DocAdd {
        file: file.to_owned(),
        order: "a0".into(),
        folder,
        ..DocAdd::default()
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn who(said: Option<Seen>) -> Vec<String> {
    said.unwrap_or_default().by.into_keys().collect()
}

#[test]
fn a_menu_on_a_document_tells_only_the_plugins_that_may_read_it() {
    let mut state = State::default();
    let work = folder(&mut state);
    let inside = doc(&mut state, "pc-1", Some(work));
    doc(&mut state, "pc-2", None);
    let all = [
        given("everywhere", &["docs.read"]),
        given("locked-too", &["docs.read", "docs.locked"]),
        holding(
            "one-folder",
            vec![grant("docs.read", Reach::Folder(work.to_string()))],
        ),
        given("none", &ALL),
    ];

    let first = seen(&state, &all, Bar::Doc, "pc-1").unwrap();
    assert_eq!((first.locked, first.archived), (false, false));
    assert_eq!(first.by["everywhere"].as_deref(), Some("doc"));
    assert_eq!(who(Some(first)), ["everywhere", "locked-too", "one-folder"]);
    assert_eq!(
        who(seen(&state, &all, Bar::Doc, "pc-2")),
        ["everywhere", "locked-too"]
    );
    assert_eq!(seen(&state, &all, Bar::Doc, &inside.to_string()), None);

    apply(&mut state, Op::DocLock { id: inside });
    let shut = seen(&state, &all, Bar::Doc, "pc-1").unwrap();
    assert!(shut.locked);
    assert_eq!(who(Some(shut)), ["locked-too"]);
}

#[test]
fn a_menu_on_a_task_a_list_or_a_folder_tells_only_those_that_reach_it() {
    let mut state = State::default();
    let (list, task) = (Ulid::generate(), Ulid::generate());
    let d = ListAdd {
        name: "Home".into(),
        order: "a0".into(),
        color: None,
    };
    apply(&mut state, Op::ListAdd { id: list, d });
    let d = TaskAdd {
        list: Some(list),
        ..TaskAdd::new("Water the plants", "a0")
    };
    apply(&mut state, Op::TaskAdd { id: task, d });
    let work = folder(&mut state);
    let all = [
        given("docs", &["docs.read"]),
        given("tasks", &["tasks.read"]),
        holding(
            "other-list",
            vec![grant("tasks.read", Reach::List("other".to_owned()))],
        ),
    ];

    let of = |state: &State, at, id: Ulid| seen(state, &all, at, &id.to_string());
    assert_eq!(who(of(&state, Bar::Tasks, task)), ["tasks"]);
    assert_eq!(who(of(&state, Bar::List, list)), ["tasks"]);
    assert_eq!(who(of(&state, Bar::Folder, work)), ["docs"]);
    assert_eq!(of(&state, Bar::View, work), None);
    assert_eq!(of(&state, Bar::Folder, list), None);

    apply(&mut state, Op::ListArchive { id: list });
    assert!(of(&state, Bar::List, list).unwrap().archived);
}
