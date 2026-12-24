use std::collections::BTreeMap;

use super::*;
use serde_json::json;
use tisty_core::Op;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, ListAdd, Said, TaskAdd};
use tisty_core::model::{Dropped, LogEntry, Record, RecordKind, RecordStage, Tag, TaskId};
use tisty_plugin::manifest::{Reach, Root};
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

// Ids follow what was made before, so two states built the same way hold the same ids.
fn fresh(state: &State) -> Ulid {
    let made = state.tasks.len() + state.docs.len() + state.folders.len() + state.lists.len();
    Ulid::from_parts(1_700_000_000_000 + made as u64, 7)
}

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn list(state: &mut State) -> Ulid {
    let id = fresh(state);
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    apply(state, Op::ListAdd { id, d });
    id
}

fn task_in(state: &mut State, title: &str, list: Option<Ulid>) -> TaskId {
    let id = fresh(state);
    let mut d = TaskAdd::new(title, "a0");
    d.list = list;
    apply(state, Op::TaskAdd { id, d });
    id
}

fn task(state: &mut State, title: &str) -> TaskId {
    task_in(state, title, None)
}

fn folder(state: &mut State) -> Ulid {
    let id = fresh(state);
    let d = FolderAdd {
        name: "F".into(),
        order: "a0".into(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn kept(state: &mut State, docs: &Path, body: &str, add: DocAdd) -> Ulid {
    let id = fresh(state);
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), body).unwrap();
    let d = DocAdd {
        file,
        order: "a0".into(),
        ..add
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn doc(state: &mut State, docs: &Path, body: &str) -> Ulid {
    kept(state, docs, body, DocAdd::default())
}

fn doc_in(state: &mut State, docs: &Path, body: &str, folder: Ulid) -> Ulid {
    let folder = Some(folder);
    kept(
        state,
        docs,
        body,
        DocAdd {
            folder,
            ..DocAdd::default()
        },
    )
}

fn page(state: &mut State, docs: &Path, body: &str, of: TaskId) -> Ulid {
    let task_of = Some(of);
    kept(
        state,
        docs,
        body,
        DocAdd {
            task_of,
            ..DocAdd::default()
        },
    )
}

fn diary_book(state: &mut State, docs: &Path, body: &str) -> Ulid {
    let said = Some(Said {
        diary: true,
        kinds: None,
        ..Said::default()
    });
    kept(
        state,
        docs,
        body,
        DocAdd {
            said,
            ..DocAdd::default()
        },
    )
}

fn hidden_from_plugins(state: &mut State, kind: &str) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        tisty_core::api::documents::policy::POLICY_FROM + jiff::SignedDuration::from_hours(1),
        Op::DocPolicy(tisty_core::api::documents::policy::Declared {
            kind: kind.into(),
            d: tisty_core::api::documents::policy::Word::from(json!({ "plugins": "hidden" })),
        }),
    ));
}

fn file_of(state: &State, id: Ulid) -> String {
    state.docs[&id].file.clone()
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

// Each test names its own plugin: what a search keeps between calls is shared by every test.
fn holding(who: &str, granted: Vec<Grant>) -> Installed {
    Installed {
        id: who.to_owned(),
        name: "Kanban".to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Loose,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        sealed_by: None,
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn reader(who: &str) -> Installed {
    holding(
        who,
        vec![
            grant("tasks.read", Reach::Everything),
            grant("docs.read", Reach::Everything),
        ],
    )
}

fn unlocked(who: &str) -> Installed {
    let mut record = reader(who);
    record.granted.push(grant("docs.locked", Reach::Everything));
    record
}

fn room() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn ask(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: Value,
) -> Result<Value, Fault> {
    let said = asked(state, record, method, &args, &|| false)?;
    Ok(found(&said, docs, &|| false)?)
}

fn search_for(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    query: &str,
) -> Value {
    ask(state, docs, record, method, json!({ "query": query })).unwrap()
}

fn ids(said: &Value) -> Vec<String> {
    let mut out: Vec<String> = said["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    out.sort();
    out
}

fn ids_of(
    state: &State,
    record: &Installed,
    method: Method,
    query: &str,
    docs: &Path,
) -> Vec<String> {
    ids(&search_for(state, docs, record, method, query))
}

#[test]
fn a_task_outside_the_list_a_dropped_one_and_a_folded_one_are_not_found() {
    let tmp = room();
    let mut state = State::default();
    let (home, work) = (list(&mut state), list(&mut state));
    let inside = task_in(&mut state, "zephyr inside", Some(home));
    task_in(&mut state, "zephyr outside", Some(work));
    let dropped = task_in(&mut state, "zephyr dropped", Some(home));
    let folded = task_in(&mut state, "zephyr folded", Some(home));
    apply(&mut state, Op::TaskDrop { id: dropped });
    apply(&mut state, Op::TaskHide { id: folded });
    let only_home = holding(
        "tasks-in-reach",
        vec![grant("tasks.read", Reach::List(home.to_string()))],
    );

    let said = ids_of(
        &state,
        &only_home,
        Method::TasksSearch,
        "zephyr",
        tmp.path(),
    );

    assert_eq!(said, [inside.to_string()]);
}

#[test]
fn a_done_task_is_found_and_says_so() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "zephyr finished");
    apply(&mut state, Op::TaskDone { id, filled: false });

    let said = search_for(
        &state,
        tmp.path(),
        &reader("done-task"),
        Method::TasksSearch,
        "zephyr",
    );

    assert_eq!(said["items"][0]["id"], id.to_string());
    assert_eq!(said["items"][0]["closed"], true);
}

#[test]
fn a_word_only_in_what_tasks_get_does_not_give_is_not_found_but_a_tag_is() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Plain");
    let told = state.tasks.get_mut(&id).unwrap();
    told.log.push(LogEntry {
        id: Ulid::from_parts(1, 1),
        at: jiff::Timestamp::from_millisecond(1).unwrap(),
        tz: None,
        body: "a journalword".into(),
        by: None,
        via: None,
        replaces: None,
        step: None,
    });
    told.records.push(Record {
        id: Ulid::from_parts(1, 2),
        step: None,
        kind: RecordKind::Issue,
        title: "a recordword".into(),
        url: None,
        stage: RecordStage::Open,
        why: None,
        repo: None,
        branch: None,
        commit: None,
        at: jiff::Timestamp::from_millisecond(1).unwrap(),
        by: DeviceId("dev_a".into()),
        via: None,
    });
    told.tags = vec![Tag::new("tagword").unwrap()];
    told.source = Some("sourceword".into());
    told.steps.push(Step {
        id: Ulid::from_parts(1, 3),
        text: "a step".into(),
        order: "a0".into(),
        dropped: Some(Dropped {
            why: "reasonword".into(),
            at: jiff::Timestamp::from_millisecond(1).unwrap(),
            by: DeviceId("dev_a".into()),
            via: None,
        }),
        ..Step::default()
    });

    for word in ["journalword", "recordword", "tagword", "reasonword"] {
        let own = state.searching(word, Scope::Either, usize::MAX).0;
        assert_eq!(own.len(), 1, "Tisty's own search finds {word}");
    }
    for word in ["journalword", "recordword", "sourceword", "reasonword"] {
        let said = ids_of(
            &state,
            &reader("told-words"),
            Method::TasksSearch,
            word,
            tmp.path(),
        );
        assert!(said.is_empty(), "{word} is found");
    }
    let by_tag = ids_of(
        &state,
        &reader("told-words"),
        Method::TasksSearch,
        "tagword",
        tmp.path(),
    );
    assert_eq!(by_tag, [id.to_string()]);
}

#[test]
fn a_word_in_the_title_description_step_or_page_finds_the_task_with_its_line() {
    let tmp = room();
    let mut state = State::default();
    let titled = task(&mut state, "titleword plan");
    let described = task(&mut state, "Described");
    let stepped = task(&mut state, "Stepped");
    let paged = task(&mut state, "Paged");
    state.tasks.get_mut(&described).unwrap().description = Some("first\nthe descword line".into());
    state.tasks.get_mut(&stepped).unwrap().steps.push(Step {
        id: Ulid::from_parts(1, 3),
        text: "do the stepword".into(),
        order: "a0".into(),
        ..Step::default()
    });
    page(
        &mut state,
        tmp.path(),
        "# Notes\n\nthe pageword line\n",
        paged,
    );
    let record = reader("task-lines");

    for (word, id, line) in [
        ("titleword", titled, Value::Null),
        ("descword", described, json!("the descword line")),
        ("stepword", stepped, json!("do the stepword")),
        ("pageword", paged, json!("the pageword line")),
    ] {
        let said = search_for(&state, tmp.path(), &record, Method::TasksSearch, word);
        assert_eq!(ids(&said), [id.to_string()], "{word}");
        assert_eq!(said["items"][0]["line"], line, "{word}");
    }
}

#[test]
fn a_locked_task_page_is_searched_only_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving");
    let shut = page(&mut state, tmp.path(), "# Notes\n\nthe pageword line\n", id);
    apply(&mut state, Op::DocLock { id: shut });

    let without = ids_of(
        &state,
        &reader("locked-page"),
        Method::TasksSearch,
        "pageword",
        tmp.path(),
    );
    let with = ids_of(
        &state,
        &unlocked("locked-page"),
        Method::TasksSearch,
        "pageword",
        tmp.path(),
    );

    assert!(without.is_empty());
    assert_eq!(with, [id.to_string()]);
}

#[test]
fn a_doc_outside_the_folder_is_not_found() {
    let tmp = room();
    let mut state = State::default();
    let (top, other) = (folder(&mut state), folder(&mut state));
    let inside = doc_in(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n", top);
    doc_in(
        &mut state,
        tmp.path(),
        "# Notes\n\nthe zephyr line\n",
        other,
    );
    doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    let only_top = holding(
        "docs-in-reach",
        vec![grant("docs.read", Reach::Folder(top.to_string()))],
    );

    let said = search_for(&state, tmp.path(), &only_top, Method::DocsSearch, "zephyr");

    assert_eq!(ids(&said), [file_of(&state, inside)]);
    assert_eq!(said["items"][0]["line"], "the zephyr line");
}

#[test]
fn the_diary_is_found_only_by_the_private_type_that_names_it() {
    let tmp = room();
    let mut state = State::default();
    let book = diary_book(&mut state, tmp.path(), "# Diary\n\nthe zephyr line\n");
    let day = kept(
        &mut state,
        tmp.path(),
        "# Monday\n\nthe zephyr line\n",
        DocAdd {
            page_of: Some(book),
            ..DocAdd::default()
        },
    );
    let only_diary = Installed {
        provenance: Provenance::Listed,
        ..holding(
            "the-diary",
            vec![grant("docs.private", Reach::Type("diary".to_owned()))],
        )
    };

    let broad = ids_of(
        &state,
        &reader("the-diary"),
        Method::DocsSearch,
        "zephyr",
        tmp.path(),
    );
    let diary = ids_of(
        &state,
        &only_diary,
        Method::DocsSearch,
        "zephyr",
        tmp.path(),
    );

    assert!(broad.is_empty());
    assert_eq!(diary, [file_of(&state, book), file_of(&state, day)]);
}

#[test]
fn a_locked_or_archived_doc_is_found_only_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let plain = doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    let locked = doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    let archived = doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    apply(&mut state, Op::DocLock { id: locked });
    apply(&mut state, Op::DocArchive { id: archived });

    let without = ids_of(
        &state,
        &reader("locked-docs"),
        Method::DocsSearch,
        "zephyr",
        tmp.path(),
    );
    let with = ids_of(
        &state,
        &unlocked("locked-docs"),
        Method::DocsSearch,
        "zephyr",
        tmp.path(),
    );

    assert_eq!(without, [file_of(&state, plain)]);
    assert_eq!(
        with,
        [plain, locked, archived].map(|one| file_of(&state, one))
    );
}

#[test]
fn docs_locked_finds_what_is_locked_in_the_agents_folder_and_nothing_locked_out_of_it() {
    let tmp = room();
    let mut state = State::default();
    let agents = fresh(&state);
    let d = FolderAdd {
        name: "AGENTS".into(),
        order: "a0".into(),
        parent: None,
        icon: Some("robot".into()),
        color: None,
        computer: None,
    };
    apply(&mut state, Op::FolderAdd { id: agents, d });
    let plain = folder(&mut state);
    let line = "# Notes\n\nthe zephyr line\n";
    let rule = doc_in(&mut state, tmp.path(), line, agents);
    let noted = doc_in(&mut state, tmp.path(), line, plain);
    let loose = doc(&mut state, tmp.path(), line);
    let old = doc_in(&mut state, tmp.path(), line, plain);
    for id in [rule, noted, loose] {
        apply(&mut state, Op::DocLock { id });
    }
    apply(&mut state, Op::DocArchive { id: old });
    let read = grant("docs.read", Reach::Root(Root::Agents));
    let locked = grant("docs.locked", Reach::Everything);
    let found = |who: &str, granted: Vec<Grant>| {
        let record = holding(who, granted);
        ids_of(&state, &record, Method::DocsSearch, "zephyr", tmp.path())
    };

    assert!(found("agents-shut", vec![read.clone()]).is_empty());
    assert_eq!(
        found("agents-locked", vec![read, locked.clone()]),
        [file_of(&state, rule)]
    );
    let all = found(
        "all-locked",
        vec![grant("docs.read", Reach::Everything), locked],
    );
    assert_eq!(all.len(), 4);
}

#[test]
fn a_doc_the_person_hides_from_plugins_is_not_found() {
    let tmp = room();
    let mut state = State::default();
    let id = doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    let record = reader("hidden-by-policy");

    let before = ids_of(&state, &record, Method::DocsSearch, "zephyr", tmp.path());
    hidden_from_plugins(&mut state, "doc");
    let after = ids_of(&state, &record, Method::DocsSearch, "zephyr", tmp.path());

    assert_eq!(before, [file_of(&state, id)]);
    assert!(after.is_empty());
}

#[test]
fn a_tasks_page_never_comes_out_of_docs_search_and_a_stray_file_is_never_found() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving");
    page(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n", id);
    let loose = doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    std::fs::write(tmp.path().join("stray.md"), "# Stray\n\nthe zephyr line\n").unwrap();

    let said = ids_of(
        &state,
        &reader("task-page"),
        Method::DocsSearch,
        "zephyr",
        tmp.path(),
    );

    assert_eq!(said, [file_of(&state, loose)]);
}

#[test]
fn a_doc_holding_only_some_of_the_words_is_not_found() {
    let tmp = room();
    let mut state = State::default();
    doc(&mut state, tmp.path(), "# Notes\n\nonly alpha here\n");
    doc(&mut state, tmp.path(), "# Notes\n\nonly beta here\n");
    let record = reader("some-words");

    let some = ids_of(
        &state,
        &record,
        Method::DocsSearch,
        "alpha beta",
        tmp.path(),
    );
    let both = doc(&mut state, tmp.path(), "# Notes\n\nalpha and beta here\n");
    let all = ids_of(
        &state,
        &record,
        Method::DocsSearch,
        "alpha beta",
        tmp.path(),
    );

    assert!(some.is_empty());
    assert_eq!(all, [file_of(&state, both)]);
}

#[test]
fn a_call_without_the_permission_is_denied() {
    let state = State::default();
    let nothing = holding("no-permission", Vec::new());
    let tasks_only = holding(
        "no-permission",
        vec![grant("tasks.read", Reach::Everything)],
    );
    let docs_only = holding("no-permission", vec![grant("docs.read", Reach::Everything)]);
    let args = json!({ "query": "zephyr" });

    for (record, method) in [
        (&nothing, Method::TasksSearch),
        (&nothing, Method::DocsSearch),
        (&docs_only, Method::TasksSearch),
        (&tasks_only, Method::DocsSearch),
    ] {
        let said = crate::plugin_bridge::plan(&state, record, method, &args);
        assert_eq!(
            said.err(),
            Some(lacking(
                method.permission(),
                tisty_plugin::calls::Ask::Never
            )),
            "{method:?}"
        );
    }
}

// Many matches beyond the reach, of every kind it leaves out, change neither what is found, its order nor `more`.
fn crowded(docs: &Path, outside: bool) -> (State, Installed) {
    let mut state = State::default();
    let (home, work) = (list(&mut state), list(&mut state));
    let (top, other) = (folder(&mut state), folder(&mut state));
    for title in ["zephyr a", "zephyr b", "zephyr c"] {
        task_in(&mut state, title, Some(home));
        doc_in(
            &mut state,
            docs,
            &format!("# {title}\n\nthe zephyr line\n"),
            top,
        );
    }
    if outside {
        for n in 0..5 {
            task_in(&mut state, &format!("zephyr away {n}"), Some(work));
            let dropped = task_in(&mut state, &format!("zephyr dropped {n}"), Some(home));
            let folded = task_in(&mut state, &format!("zephyr folded {n}"), Some(home));
            apply(&mut state, Op::TaskDrop { id: dropped });
            apply(&mut state, Op::TaskHide { id: folded });
            doc_in(&mut state, docs, "# Away\n\nthe zephyr line\n", other);
            doc(&mut state, docs, "# Loose\n\nthe zephyr line\n");
        }
        let locked = doc_in(&mut state, docs, "# Locked\n\nthe zephyr line\n", top);
        let archived = doc_in(&mut state, docs, "# Old\n\nthe zephyr line\n", top);
        apply(&mut state, Op::DocLock { id: locked });
        apply(&mut state, Op::DocArchive { id: archived });
        diary_book(&mut state, docs, "# Diary\n\nthe zephyr line\n");
    }
    let record = holding(
        "same-answer",
        vec![
            grant("tasks.read", Reach::List(home.to_string())),
            grant("docs.read", Reach::Folder(top.to_string())),
        ],
    );
    (state, record)
}

#[test]
fn what_lies_beyond_the_reach_changes_nothing_of_the_answer() {
    let (lean_room, crowd_room) = (room(), room());
    let (lean, record) = crowded(lean_room.path(), false);
    let (crowd, _) = crowded(crowd_room.path(), true);

    for method in [Method::TasksSearch, Method::DocsSearch] {
        for limit in [2, 20] {
            let args = json!({ "query": "zephyr", "limit": limit });
            let few = ask(&lean, lean_room.path(), &record, method, args.clone()).unwrap();
            let many = ask(&crowd, crowd_room.path(), &record, method, args).unwrap();
            assert_eq!(few["more"], limit == 2, "{method:?}");
            assert_eq!(
                serde_json::to_string(&few).unwrap(),
                serde_json::to_string(&many).unwrap(),
                "{method:?} {limit}"
            );
        }
    }
}

#[test]
fn the_tasks_the_search_reads_are_those_in_reach_told_as_tasks_get_tells_them() {
    let tmp = room();
    let mut state = State::default();
    let (home, work) = (list(&mut state), list(&mut state));
    let inside = task_in(&mut state, "Inside", Some(home));
    let away = task_in(&mut state, "Away", Some(work));
    let first = page(&mut state, tmp.path(), "# One\n", inside);
    page(&mut state, tmp.path(), "# Two\n", inside);
    page(&mut state, tmp.path(), "# Away\n", away);
    doc(&mut state, tmp.path(), "# Loose\n");
    let told = state.tasks.get_mut(&inside).unwrap();
    told.tags = vec![Tag::new("tagword").unwrap()];
    told.source = Some("sourceword".into());
    let only_home = holding(
        "reads-tasks",
        vec![
            grant("tasks.read", Reach::List(home.to_string())),
            grant("docs.read", Reach::Everything),
        ],
    );

    let said = asked(
        &state,
        &only_home,
        Method::TasksSearch,
        &json!({"query": "x"}),
        &|| false,
    )
    .unwrap();

    assert_eq!(said.readable.tasks.keys().collect::<Vec<_>>(), [&inside]);
    assert_eq!(said.readable.docs.keys().collect::<Vec<_>>(), [&first]);
    let read = &said.readable.tasks[&inside];
    assert_eq!(read.tags, [Tag::new("tagword").unwrap()]);
    assert!(read.source.is_none());
}

#[test]
fn the_documents_the_search_reads_are_those_in_reach_and_no_task_is_read() {
    let tmp = room();
    let mut state = State::default();
    let (top, other) = (folder(&mut state), folder(&mut state));
    let inside = doc_in(&mut state, tmp.path(), "# In\n", top);
    doc_in(&mut state, tmp.path(), "# Away\n", other);
    doc(&mut state, tmp.path(), "# Loose\n");
    let locked = doc_in(&mut state, tmp.path(), "# Locked\n", top);
    apply(&mut state, Op::DocLock { id: locked });
    diary_book(&mut state, tmp.path(), "# Diary\n");
    let owner = task(&mut state, "Moving");
    page(&mut state, tmp.path(), "# Page\n", owner);
    let only_top = holding(
        "reads-docs",
        vec![
            grant("tasks.read", Reach::Everything),
            grant("docs.read", Reach::Folder(top.to_string())),
        ],
    );

    let said = asked(
        &state,
        &only_top,
        Method::DocsSearch,
        &json!({"query": "x"}),
        &|| false,
    )
    .unwrap();

    assert_eq!(said.readable.docs.keys().collect::<Vec<_>>(), [&inside]);
    assert!(said.readable.tasks.is_empty());
}

#[test]
fn a_search_brings_twenty_unless_told_a_limit_from_one_to_fifty_and_says_more_is_left() {
    let tmp = room();
    let mut state = State::default();
    for n in 0..21 {
        task(&mut state, &format!("zephyr {n}"));
    }
    let record = reader("limits");
    let count = |args: Value| {
        let said = ask(&state, tmp.path(), &record, Method::TasksSearch, args).unwrap();
        (
            said["items"].as_array().unwrap().len(),
            said["more"].clone(),
        )
    };

    assert_eq!(count(json!({"query": "zephyr"})), (20, json!(true)));
    assert_eq!(
        count(json!({"query": "zephyr", "limit": 1})),
        (1, json!(true))
    );
    assert_eq!(
        count(json!({"query": "zephyr", "limit": 21})),
        (21, json!(false))
    );
    assert_eq!(
        count(json!({"query": "zephyr", "limit": 50})),
        (21, json!(false))
    );
}

#[test]
fn docs_say_more_is_left_only_when_one_is() {
    let tmp = room();
    let mut state = State::default();
    for _ in 0..3 {
        doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    }
    let record = reader("more-docs");
    let more = |limit: u32| {
        let args = json!({"query": "zephyr", "limit": limit});
        ask(&state, tmp.path(), &record, Method::DocsSearch, args).unwrap()["more"].clone()
    };

    assert_eq!(more(2), json!(true));
    assert_eq!(more(3), json!(false));
}

#[test]
fn a_limit_or_a_query_out_of_bounds_is_invalid_and_the_edges_are_not() {
    let state = State::default();
    let record = reader("bounds");
    let refused = |args: Value| {
        let said = asked(&state, &record, Method::DocsSearch, &args, &|| false);
        said.is_err_and(|why| why == Refused::Invalid)
    };
    let query = |text: &str| json!({ "query": text });

    for limit in [json!(0), json!(51), json!("x"), json!(-1), json!(1.5)] {
        assert!(
            refused(json!({"query": "a", "limit": limit.clone()})),
            "{limit}"
        );
    }
    for args in [json!({}), json!({"query": 5}), query(&"é".repeat(201))] {
        assert!(refused(args.clone()), "{args}");
    }
    for limit in [1, 50] {
        assert!(!refused(json!({"query": "a", "limit": limit})), "{limit}");
    }
    assert!(!refused(query(&"é".repeat(200))));
}

#[test]
fn a_blank_query_gives_an_empty_answer() {
    let tmp = room();
    let mut state = State::default();
    task(&mut state, "Something");
    doc(&mut state, tmp.path(), "# Notes\n");

    for method in [Method::TasksSearch, Method::DocsSearch] {
        let said = search_for(&state, tmp.path(), &reader("blank"), method, "   ");
        assert_eq!(said, json!({"items": [], "more": false}), "{method:?}");
    }
}

#[test]
fn a_second_search_of_a_kind_while_one_is_held_is_busy_and_is_freed_on_drop() {
    let now = Instant::now();
    let first = turn("one-at-a-time", Method::TasksSearch, now).unwrap();

    let again = turn("one-at-a-time", Method::TasksSearch, now);
    let docs = turn("one-at-a-time", Method::DocsSearch, now);
    let another = turn("another-plugin", Method::TasksSearch, now);

    assert_eq!(again.err(), Some(Refused::Busy));
    assert!(docs.is_ok() && another.is_ok());
    drop(first);
    assert!(turn("one-at-a-time", Method::TasksSearch, now).is_ok());
}

#[test]
fn the_twenty_first_search_in_ten_seconds_is_busy_and_the_ten_seconds_free_it() {
    let now = Instant::now();
    for _ in 0..20 {
        turn("twenty-in-ten", Method::DocsSearch, now).unwrap();
    }

    let soon = turn(
        "twenty-in-ten",
        Method::DocsSearch,
        now + A_WHILE - Duration::from_millis(1),
    );
    let later = turn("twenty-in-ten", Method::DocsSearch, now + A_WHILE);

    assert_eq!(soon.err(), Some(Refused::Busy));
    assert!(later.is_ok());
}

#[test]
fn a_search_told_to_stop_gives_what_it_has_without_panicking() {
    let tmp = room();
    let mut state = State::default();
    task(&mut state, "zephyr plan");
    doc(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n");
    let args = json!({"query": "zephyr"});

    for method in [Method::TasksSearch, Method::DocsSearch] {
        let record = reader("stopped");
        let before = asked(&state, &record, method, &args, &|| false).unwrap();
        assert!(found(&before, tmp.path(), &|| true).is_ok(), "{method:?}");
        let within = asked(&state, &record, method, &args, &|| true).unwrap();
        let said = found(&within, tmp.path(), &|| true).unwrap();
        if method == Method::DocsSearch {
            assert_eq!(said["items"], json!([]));
        }
    }
}

#[test]
fn a_found_page_names_the_document_above_only_where_that_one_is_read_too() {
    let tmp = room();
    let mut state = State::default();
    let near = doc(&mut state, tmp.path(), "# Near\n");
    let said = Some(Said {
        brainstorm: true,
        ..Said::default()
    });
    let sheet = DocAdd {
        said,
        ..DocAdd::default()
    };
    let far = kept(&mut state, tmp.path(), "# Ideas\n", sheet);
    let mut under = |above: Ulid| {
        let add = DocAdd {
            page_of: Some(above),
            ..DocAdd::default()
        };
        kept(&mut state, tmp.path(), "# Page\n\nthe zephyr line\n", add)
    };
    let (told, untold) = (under(near), under(far));
    let [near, told, untold] = [near, told, untold].map(|id| file_of(&state, id));
    hidden_from_plugins(&mut state, "ideas");
    let record = reader("pages-in-reach");

    let said = search_for(&state, tmp.path(), &record, Method::DocsSearch, "zephyr");

    let mut both = vec![told.clone(), untold];
    both.sort();
    assert_eq!(ids(&said), both);
    for one in said["items"].as_array().unwrap() {
        let above = match one["id"] == json!(told) {
            true => json!(near),
            false => Value::Null,
        };
        assert_eq!(one["pageOf"], above);
    }
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
