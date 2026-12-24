use std::collections::BTreeMap;

use super::*;
use serde_json::json;
use tisty_core::Op;
use tisty_core::event::{DeviceId, DocAdd, Event, FolderAdd, ListAdd, TaskAdd};
use tisty_core::model::TaskId;
use tisty_platform::{Current, Folders};
use tisty_plugin::calls::MOST_RUNNING_EACH;
use tisty_plugin::calls::{Ask, Lacks};
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

fn apply(state: &mut State, op: Op) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(1).unwrap(),
        op,
    ));
}

fn list(state: &mut State) -> Ulid {
    let id = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    apply(state, Op::ListAdd { id, d });
    id
}

fn task(state: &mut State, title: &str, list: Option<Ulid>) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    d.list = list;
    apply(state, Op::TaskAdd { id, d });
    id
}

fn folder(state: &mut State, parent: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: "F".into(),
        order: "a0".into(),
        parent,
        icon: None,
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn doc_with(
    state: &mut State,
    docs: &Path,
    body: &str,
    folder: Option<Ulid>,
    page_of: Option<Ulid>,
    task_of: Option<TaskId>,
) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file,
        order: "a0".into(),
        folder,
        page_of,
        task_of,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn doc(state: &mut State, docs: &Path, body: &str, folder: Option<Ulid>) -> Ulid {
    doc_with(state, docs, body, folder, None, None)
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
        sealed_by: None,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn everything() -> Installed {
    holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ])
}

fn unlocked() -> Installed {
    holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("docs.locked", Reach::Everything),
    ])
}

fn room() -> tempfile::TempDir {
    tempfile::tempdir().unwrap()
}

fn ids(value: &Value) -> Vec<String> {
    let mut out: Vec<String> = value["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    out.sort();
    out
}

fn sorted(mut ids: Vec<String>) -> Vec<String> {
    ids.sort();
    ids
}

fn ask(
    state: &State,
    docs: &Path,
    record: &Installed,
    method: Method,
    args: Value,
) -> Result<Value, Refused> {
    answer(state, docs, record, method, &args)
}

#[test]
fn tasks_list_brings_only_open_tasks_in_reach() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    let in_work = task(&mut state, "Work", Some(work));
    let loose = task(&mut state, "Loose", None);
    let done = task(&mut state, "Done", Some(home));
    let dropped = task(&mut state, "Dropped", Some(home));
    apply(
        &mut state,
        Op::TaskDone {
            id: done,
            filled: false,
        },
    );
    apply(&mut state, Op::TaskDrop { id: dropped });

    let all = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&all),
        sorted(vec![
            in_home.to_string(),
            in_work.to_string(),
            loose.to_string()
        ])
    );

    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);
    let some = ask(&state, tmp.path(), &only_home, Method::TasksList, json!({})).unwrap();
    assert_eq!(ids(&some), vec![in_home.to_string()]);
}

#[test]
fn a_task_put_out_of_sight_is_neither_listed_nor_read_nor_shown_and_nor_is_its_page() {
    let tmp = room();
    let mut state = State::default();
    let seen = task(&mut state, "Seen", None);
    let hidden = task(&mut state, "Hidden", None);
    let page = doc_with(&mut state, tmp.path(), "page", None, None, Some(hidden));
    apply(&mut state, Op::TaskHide { id: hidden });
    let record = everything();

    let all = ask(&state, tmp.path(), &record, Method::TasksList, json!({})).unwrap();
    assert_eq!(ids(&all), vec![seen.to_string()]);

    let read = |method, id: String| ask(&state, tmp.path(), &record, method, json!({"id": id}));
    assert!(read(Method::TasksGet, seen.to_string()).is_ok());
    assert_eq!(
        read(Method::TasksGet, hidden.to_string()),
        Err(Refused::Missing)
    );
    assert_eq!(
        read(Method::DocsGet, seen_file(&state, page)),
        Err(Refused::Missing)
    );

    let sight = sight(&state, &record);
    assert!(!sight.shows(&hidden.to_string()));
    assert!(!sight.shows(&seen_file(&state, page)));
}

#[test]
fn tasks_list_narrows_to_the_list_asked_for() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    task(&mut state, "Work", Some(work));

    let found = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksList,
        json!({"list": home.to_string()}),
    )
    .unwrap();
    assert_eq!(ids(&found), vec![in_home.to_string()]);
    assert_eq!(found["items"][0]["title"], "Home");
    assert_eq!(found["items"][0]["closed"], false);
    assert_eq!(found["items"][0]["list"], home.to_string());
}

#[test]
fn asking_for_a_list_outside_the_reach_brings_nothing() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    task(&mut state, "Work", Some(work));
    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);

    let found = ask(
        &state,
        tmp.path(),
        &only_home,
        Method::TasksList,
        json!({"list": work.to_string()}),
    )
    .unwrap();
    assert!(found["items"].as_array().unwrap().is_empty());
}

#[test]
fn a_list_argument_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::TasksList,
            json!({"list": 3})
        ),
        Err(Refused::Invalid)
    );
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsList,
            json!({"folder": ["a"]})
        ),
        Err(Refused::Invalid)
    );
}

#[test]
fn tasks_get_denies_a_task_outside_the_reach() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let id = task(&mut state, "Work", Some(work));
    let only_home = holding(vec![grant("tasks.read", Reach::List(home.to_string()))]);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &only_home,
            Method::TasksGet,
            json!({"id": id.to_string()})
        ),
        Err(Refused::Missing)
    );
}

#[test]
fn tasks_get_denies_a_dropped_task_and_an_unknown_one() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Gone", None);
    apply(&mut state, Op::TaskDrop { id });

    for asked in [id, Ulid::generate()] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &everything(),
                Method::TasksGet,
                json!({"id": asked.to_string()})
            ),
            Err(Refused::Missing)
        );
    }
}

#[test]
fn tasks_get_with_a_bad_or_missing_id_is_invalid() {
    let tmp = room();
    let state = State::default();
    for args in [json!({}), json!({"id": "nope"}), json!({"id": 7})] {
        assert_eq!(
            ask(&state, tmp.path(), &everything(), Method::TasksGet, args),
            Err(Refused::Invalid)
        );
    }
}

#[test]
fn tasks_get_brings_the_task_without_a_page_when_it_has_none() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Plain", None);

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        json!({"id": id.to_string()}),
    )
    .unwrap();
    assert_eq!(got["id"], id.to_string());
    assert_eq!(got["title"], "Plain");
    assert!(got["page"].is_null());
    assert!(got["steps"].as_array().unwrap().is_empty());
}

#[test]
fn tasks_get_includes_the_page_of_the_task() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving", None);
    doc_with(
        &mut state,
        tmp.path(),
        "# Moving\n\nbox it\n",
        None,
        None,
        Some(id),
    );

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        json!({"id": id.to_string()}),
    )
    .unwrap();
    assert_eq!(got["page"]["text"], "# Moving\n\nbox it\n");
    assert_eq!(got["page"]["cut"], false);
}

#[test]
fn a_locked_task_page_is_left_out_unless_docs_locked_is_granted() {
    let tmp = room();
    let mut state = State::default();
    let id = task(&mut state, "Moving", None);
    let page = doc_with(&mut state, tmp.path(), "secret", None, None, Some(id));
    apply(&mut state, Op::DocLock { id: page });
    let args = json!({"id": id.to_string()});

    let without = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::TasksGet,
        args.clone(),
    )
    .unwrap();
    assert!(without["page"].is_null());
    assert_eq!(without["title"], "Moving");

    let with = ask(&state, tmp.path(), &unlocked(), Method::TasksGet, args).unwrap();
    assert_eq!(with["page"]["text"], "secret");
}

#[test]
fn docs_list_follows_the_folder_reach_into_subfolders() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let sub = folder(&mut state, Some(top));
    let other = folder(&mut state, None);
    let in_top = doc(&mut state, tmp.path(), "a", Some(top));
    let in_sub = doc(&mut state, tmp.path(), "b", Some(sub));
    doc(&mut state, tmp.path(), "c", Some(other));
    doc(&mut state, tmp.path(), "d", None);
    let only_top = holding(vec![grant("docs.read", Reach::Folder(top.to_string()))]);

    let found = ask(&state, tmp.path(), &only_top, Method::DocsList, json!({})).unwrap();
    assert_eq!(
        ids(&found),
        sorted(vec![seen_file(&state, in_top), seen_file(&state, in_sub)])
    );

    let narrowed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({"folder": sub.to_string()}),
    )
    .unwrap();
    assert_eq!(ids(&narrowed), vec![seen_file(&state, in_sub)]);
}

#[test]
fn docs_list_hides_locked_and_archived_docs_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let open = doc(&mut state, tmp.path(), "a", None);
    let locked = doc(&mut state, tmp.path(), "b", None);
    let archived = doc(&mut state, tmp.path(), "c", None);
    apply(&mut state, Op::DocLock { id: locked });
    apply(&mut state, Op::DocArchive { id: archived });

    let without = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(ids(&without), vec![seen_file(&state, open)]);

    let with = ask(&state, tmp.path(), &unlocked(), Method::DocsList, json!({})).unwrap();
    assert_eq!(
        ids(&with),
        sorted(vec![
            seen_file(&state, open),
            seen_file(&state, locked),
            seen_file(&state, archived)
        ])
    );
}

#[test]
fn a_page_of_a_locked_doc_is_hidden_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let up = doc(&mut state, tmp.path(), "up", None);
    let page = doc_with(&mut state, tmp.path(), "page", None, Some(up), None);
    apply(&mut state, Op::DocLock { id: up });
    let args = json!({"id": seen_file(&state, page)});

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert!(!ids(&listed).contains(&seen_file(&state, page)));
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            args.clone()
        ),
        Err(Refused::Missing)
    );
    assert!(ask(&state, tmp.path(), &unlocked(), Method::DocsGet, args).is_ok());
}

#[test]
fn a_doc_in_an_archived_folder_is_hidden_without_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let shelf = folder(&mut state, None);
    let inside = doc(&mut state, tmp.path(), "inside", Some(shelf));
    apply(&mut state, Op::FolderArchive { id: shelf });
    let args = json!({"id": seen_file(&state, inside)});

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert!(listed["items"].as_array().unwrap().is_empty());
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            args.clone()
        ),
        Err(Refused::Missing)
    );
    let with = ask(&state, tmp.path(), &unlocked(), Method::DocsGet, args).unwrap();
    assert_eq!(with["body"]["text"], "inside");
}

#[test]
fn docs_read_returns_the_body_and_the_card() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let id = doc(&mut state, tmp.path(), "# Hi\n\nthere\n", Some(top));

    let got = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsGet,
        json!({"id": seen_file(&state, id)}),
    )
    .unwrap();
    assert_eq!(got["id"], seen_file(&state, id));
    assert_eq!(got["folder"], top.to_string());
    assert_eq!(got["body"]["text"], "# Hi\n\nthere\n");
    assert_eq!(got["body"]["cut"], false);
}

#[test]
fn a_document_is_named_by_one_id_in_the_list_the_read_and_the_links_and_never_by_its_ulid() {
    let tmp = room();
    let (paths, state, _, _, plans, _) = lived_in(tmp.path());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    let ulid = state.papers().find(|kept| kept.file == plans).unwrap().id;
    let call = |method, args: Value| answer_in(&state, &paths, &record, method, &args);

    let listed = call(Method::DocsList, json!({})).unwrap();
    assert_eq!(ids(&listed), vec![plans.clone()]);
    let found = listed["items"][0]["id"].clone();

    let read = call(Method::DocsGet, json!({"id": found})).unwrap();
    assert_eq!(read["id"], found);
    assert_eq!(read["body"]["text"], "# Plans\n");

    let network = call(Method::LinksGetNetwork, json!({})).unwrap();
    let nodes = network["nodes"].as_array().unwrap();
    assert!(nodes.iter().any(|one| one["id"] == found), "{network}");
    let card = call(Method::LinksGetCard, json!({"id": found})).unwrap();
    assert_eq!(card["id"], found, "{card}");

    assert_eq!(
        call(Method::DocsGet, json!({"id": ulid.to_string()})),
        Err(Refused::Missing)
    );
}

#[test]
fn docs_read_cuts_a_body_past_the_longest() {
    let tmp = room();
    let mut state = State::default();
    let exact = doc(&mut state, tmp.path(), &"a".repeat(LONGEST_BODY), None);
    let over = doc(&mut state, tmp.path(), &"b".repeat(LONGEST_BODY + 5), None);

    let whole = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsGet,
        json!({"id": seen_file(&state, exact)}),
    )
    .unwrap();
    assert_eq!(whole["body"]["cut"], false);

    let short = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsGet,
        json!({"id": seen_file(&state, over)}),
    )
    .unwrap();
    assert_eq!(short["body"]["cut"], true);
    assert_eq!(
        short["body"]["text"].as_str().unwrap().chars().count(),
        LONGEST_BODY
    );
}

#[test]
fn docs_read_outside_the_reach_or_unknown_is_denied_and_a_missing_id_invalid() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, None);
    let other = folder(&mut state, None);
    let id = doc(&mut state, tmp.path(), "x", Some(other));
    let only_top = holding(vec![grant("docs.read", Reach::Folder(top.to_string()))]);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &only_top,
            Method::DocsGet,
            json!({"id": seen_file(&state, id)})
        ),
        Err(Refused::Missing)
    );
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            json!({"id": Ulid::generate().to_string()})
        ),
        Err(Refused::Missing)
    );
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            json!({"id": "nope"})
        ),
        Err(Refused::Missing)
    );
    for args in [
        json!({}),
        json!({"id": ""}),
        json!({"id": 1}),
        json!({"id": null}),
    ] {
        assert_eq!(
            ask(&state, tmp.path(), &everything(), Method::DocsGet, args),
            Err(Refused::Invalid)
        );
    }
}

#[test]
fn a_record_that_is_not_ready_is_not_opened() {
    let approved = Approved::default();
    let mut stale = everything();
    stale.api = "2.0.0".to_owned();
    assert!(!approved.open(stale));
    assert!(approved.record("kanban-board").is_none());
    let mut garbled = everything();
    garbled.api = "garbage".to_owned();
    assert!(!approved.open(garbled));
}

#[test]
fn a_ready_record_is_opened_and_closing_removes_it() {
    let approved = Approved::default();
    assert!(approved.open(everything()));
    assert_eq!(approved.record("kanban-board"), Some(everything()));
    approved.close("kanban-board");
    assert!(approved.record("kanban-board").is_none());
    approved.close("kanban-board");
}

#[test]
fn renewing_replaces_the_record_of_a_plugin_that_is_open() {
    let approved = Approved::default();
    assert!(approved.open(everything()));
    let mut fresh = everything();
    fresh.linked = vec!["{home}/.claude/skills/**".to_owned()];
    approved.renew(fresh.clone());
    assert_eq!(approved.record("kanban-board"), Some(fresh));
}

#[test]
fn a_permission_turned_off_is_denied_on_the_very_next_call() {
    let tmp = room();
    let mut state = State::default();
    let page = doc(&mut state, tmp.path(), "plain", None);
    let approved = Approved::default();
    let record = holding(vec![grant("docs.read", Reach::Everything)]);
    assert!(approved.open(record.clone()));
    let asked = || {
        let held = approved.record(&record.id).unwrap();
        ask(
            &state,
            tmp.path(),
            &held,
            Method::DocsGet,
            json!({"id": seen_file(&state, page)}),
        )
    };
    assert!(asked().is_ok());

    let mut off = record.clone();
    off.granted.clear();
    approved.renew(off);
    assert_eq!(
        asked(),
        Err(lacking("docs.read", tisty_plugin::calls::Ask::Settings))
    );
}

#[test]
fn a_record_of_another_level_or_package_closes_the_plugin_until_it_is_judged_again() {
    let judged = named("kanban-board", Provenance::Listed);
    let raised = named("kanban-board", Provenance::Reviewed);
    let mut swapped = judged.clone();
    swapped.print = "another".to_owned();

    for other in [raised, swapped] {
        let approved = Approved::default();
        assert!(approved.open(judged.clone()));
        approved.renew(other.clone());
        assert!(approved.record("kanban-board").is_none());

        assert!(approved.open(judged.clone()));
        approved.catch_up(|_| Some(other.clone()));
        assert!(approved.record("kanban-board").is_none());
    }
}

#[test]
fn renewing_does_not_open_a_plugin_that_is_not_open() {
    let approved = Approved::default();
    approved.renew(everything());
    assert!(approved.record("kanban-board").is_none());
}

#[test]
fn renewing_with_a_record_that_is_not_ready_closes_the_plugin() {
    let approved = Approved::default();
    assert!(approved.open(everything()));
    let mut stale = everything();
    stale.api = "2.0.0".to_owned();
    approved.renew(stale);
    assert_eq!(approved.record("kanban-board"), None);
}

#[test]
fn taking_back_what_a_plugin_needs_closes_it_and_ends_its_running_call() {
    let approved = Approved::default();
    let mut whole = everything();
    whole.declared[0].required = true;
    whole.granted[0].required = true;
    assert!(approved.open(whole.clone()));
    assert!(approved.stands(&whole, Method::DocsGet));

    let mut short = whole.clone();
    short.granted.remove(0);
    approved.renew(short);

    assert!(approved.record("kanban-board").is_none());
    assert!(
        !approved.stands(&whole, Method::DocsGet),
        "a call under another permission ends too"
    );
}

#[test]
fn keep_holds_only_what_it_was_last_given_and_ready() {
    let approved = Approved::default();
    let mut other = everything();
    other.id = "other-board".to_owned();
    approved.keep([everything()]);
    approved.keep([other.clone()]);
    assert!(approved.record("kanban-board").is_none());
    assert_eq!(approved.record("other-board"), Some(other.clone()));
    let mut stale = other;
    stale.api = "2.0.0".to_owned();
    approved.keep([stale]);
    assert!(approved.record("other-board").is_none());
}

#[test]
fn refusals_carry_their_code() {
    assert_eq!(Refused::Unknown.code(), "unknown");
    assert_eq!(Refused::Denied.code(), "denied");
    assert_eq!(Refused::Invalid.code(), "invalid");
}

#[test]
fn folders_up_walks_to_the_root_and_stops_on_a_missing_parent() {
    let mut state = State::default();
    let top = folder(&mut state, None);
    let sub = folder(&mut state, Some(top));
    assert_eq!(
        folders_up(&state, Some(sub)),
        vec![sub.to_string(), top.to_string()]
    );
    assert!(folders_up(&state, None).is_empty());
}

fn links_only() -> Installed {
    holding(vec![grant("links.read", Reach::Everything)])
}

fn seen_file(state: &State, id: Ulid) -> String {
    state.docs[&id].file.clone()
}

#[test]
fn sight_with_links_read_alone_shows_no_task_and_no_document() {
    let tmp = room();
    let mut state = State::default();
    let one = task(&mut state, "Moving", None);
    let page = doc(&mut state, tmp.path(), "# Plans", None);

    let seen = sight(&state, &links_only());

    assert!(!seen.shows(&one.to_string()));
    assert!(!seen.shows(&seen_file(&state, page)));
}

#[test]
fn sight_shows_what_the_list_and_folder_reach_covers_and_nothing_else() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let in_home = task(&mut state, "Home", Some(home));
    let in_work = task(&mut state, "Work", Some(work));
    let mine = folder(&mut state, None);
    let other = folder(&mut state, None);
    let in_mine = doc(&mut state, tmp.path(), "a", Some(mine));
    let in_other = doc(&mut state, tmp.path(), "b", Some(other));
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
        grant("docs.read", Reach::Folder(mine.to_string())),
    ]);

    let seen = sight(&state, &record);

    assert!(seen.shows(&in_home.to_string()));
    assert!(seen.shows(&seen_file(&state, in_mine)));
    assert!(!seen.shows(&in_work.to_string()));
    assert!(!seen.shows(&seen_file(&state, in_other)));
}

#[test]
fn sight_leaves_out_a_dropped_task_and_a_document_out_of_sight() {
    let tmp = room();
    let mut state = State::default();
    let kept = task(&mut state, "Kept", None);
    let dropped = task(&mut state, "Dropped", None);
    apply(&mut state, Op::TaskDrop { id: dropped });
    let shelf = folder(&mut state, None);
    let archived = doc(&mut state, tmp.path(), "old", Some(shelf));
    apply(&mut state, Op::DocArchive { id: archived });
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);

    let seen = sight(&state, &record);

    assert!(seen.shows(&kept.to_string()));
    assert!(!seen.shows(&dropped.to_string()));
    assert!(!seen.shows(&seen_file(&state, archived)));
}

#[test]
fn a_locked_document_and_a_locked_task_page_are_shown_only_with_docs_locked() {
    let tmp = room();
    let mut state = State::default();
    let secret = doc(&mut state, tmp.path(), "secret", None);
    apply(&mut state, Op::DocLock { id: secret });
    let owner = task(&mut state, "Moving", None);
    let page = doc_with(&mut state, tmp.path(), "page", None, None, Some(owner));
    apply(&mut state, Op::DocLock { id: page });
    let plain = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    let opened = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("docs.locked", Reach::Everything),
    ]);

    let without = sight(&state, &plain);
    let with = sight(&state, &opened);

    assert!(!without.shows(&seen_file(&state, secret)));
    assert!(!without.shows(&seen_file(&state, page)));
    assert!(without.shows(&owner.to_string()));
    assert!(with.shows(&seen_file(&state, secret)));
    assert!(with.shows(&seen_file(&state, page)));
}

// One document of each kind a plugin may be kept from, and one of none.
fn one_of_each(state: &mut State, docs: &Path) -> Vec<(&'static str, Ulid)> {
    let plain = doc(state, docs, "plain", None);
    let locked = doc(state, docs, "locked", None);
    apply(state, Op::DocLock { id: locked });
    let archived = doc(state, docs, "archived", None);
    apply(state, Op::DocArchive { id: archived });
    let shelf = folder(state, None);
    let shelved = doc(state, docs, "shelved", Some(shelf));
    apply(state, Op::FolderArchive { id: shelf });

    let mother = task(state, "Moving", None);
    let closed = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), "closed").unwrap();
    let d = DocAdd {
        file,
        order: "a0".into(),
        said: Some(tisty_core::event::Said {
            with_task: Some(Some(mother)),
            ..Default::default()
        }),
        ..DocAdd::default()
    };
    apply(state, Op::DocAdd { id: closed, d });
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        jiff::Timestamp::from_millisecond(2).unwrap(),
        Op::TaskDone {
            id: mother,
            filled: false,
        },
    ));

    let words = task(state, "Packing", None);
    let page = doc_with(state, docs, "page", None, None, Some(words));
    let diary = diary_book(state, docs, None);
    let ideas = ideas_sheet(state, docs);
    told_after_the_cut(state, "ideas", json!({ "plugins": "hidden" }));
    vec![
        ("plain", plain),
        ("locked", locked),
        ("archived", archived),
        ("shelved", shelved),
        ("closed", closed),
        ("page", page),
        ("diary", diary),
        ("ideas", ideas),
    ]
}

#[test]
fn sight_shows_the_same_whether_or_not_it_asks_what_is_put_away() {
    let tmp = room();
    let mut state = State::default();
    let each = one_of_each(&mut state, tmp.path());
    let asking_always = |record: &Installed, kept: &Kept| match state.of_a_task(kept) {
        Some(task) => cards::page_reached(&state, record, kept, task),
        None => doc_judged(&state, record, kept, "docs.read", put_away(&state, kept)),
    };

    for (record, expected) in [
        (everything(), vec!["plain", "page"]),
        (
            unlocked(),
            vec!["plain", "locked", "archived", "shelved", "closed", "page"],
        ),
        (diary_only(), vec!["diary"]),
        (links_only(), vec![]),
    ] {
        let seen = sight(&state, &record);
        let shown: Vec<&str> = each
            .iter()
            .filter(|(_, id)| seen.shows(&seen_file(&state, *id)))
            .map(|(name, _)| *name)
            .collect();
        let before: Vec<&str> = each
            .iter()
            .filter(|(_, id)| asking_always(&record, &state.docs[id]))
            .map(|(name, _)| *name)
            .collect();
        assert_eq!(shown, expected);
        assert_eq!(shown, before);
    }
}

#[test]
fn sight_asks_what_is_put_away_unless_docs_locked_is_granted_now() {
    let tmp = room();
    let mut state = State::default();
    let each = one_of_each(&mut state, tmp.path());
    let asked = |record: &Installed| {
        let times = std::cell::Cell::new(0);
        sight_telling(&state, record, &|kept| {
            times.set(times.get() + 1);
            put_away(&state, kept)
        });
        times.get()
    };

    assert_eq!(asked(&unlocked()), 0);
    assert_eq!(asked(&everything()), each.len() - 1);

    let only_declared = Installed {
        declared: unlocked().declared,
        ..everything()
    };
    let approved = Approved::default();
    approved.keep([unlocked()]);
    let running = || approved.record("kanban-board").unwrap();
    assert_eq!(asked(&running()), 0);
    assert!(sight(&state, &running()).shows(&seen_file(&state, each[4].1)));

    approved.renew(only_declared);

    assert_eq!(asked(&running()), each.len() - 1);
    assert!(!sight(&state, &running()).shows(&seen_file(&state, each[4].1)));
}

fn kept_from_the_brain(state: &mut State, kind: &str) {
    let kept = json!({ "indices": ["alike", "review", "forgotten"] });
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        policy::POLICY_FROM,
        Op::DocPolicy(policy::Declared {
            kind: kind.to_owned(),
            d: policy::Word::from(kept),
        }),
    ));
}

fn drawn_for(state: &State, docs: &Path) -> Sight {
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ]);
    sight(state, &record).in_the_brain(docs, state)
}

fn as_the_native_view(state: &State, docs: &Path) {
    let seen = drawn_for(state, docs);
    let out = brainsty::kept_out(docs, state);
    for kept in state.docs.values() {
        assert_eq!(
            seen.shows(&kept.file),
            !out.contains(&kept.file),
            "{}",
            std::fs::read_to_string(docs.join(format!("{}.md", kept.file))).unwrap()
        );
    }
}

#[test]
fn the_documents_the_person_keeps_from_the_brain_are_the_ones_its_native_view_leaves_out() {
    let tmp = room();
    let mut state = State::default();
    let agents = top_folder(&mut state, "AGENTS", Some("robot"), None);
    let owner = task(&mut state, "Moving", None);
    let common = doc(&mut state, tmp.path(), "common", None);
    let words = doc_with(&mut state, tmp.path(), "words", None, None, Some(owner));
    let hung = doc_with(&mut state, tmp.path(), "hung", None, Some(words), None);
    let shelved = doc(&mut state, tmp.path(), "shelved", Some(agents));
    let rule = "---\nagent: rule\n---\n\nbe kind\n";
    let owned = doc(&mut state, tmp.path(), rule, Some(agents));
    let all = [common, words, hung, shelved, owned];
    let shown = |state: &State| {
        let seen = drawn_for(state, tmp.path());
        all.map(|id| seen.shows(&seen_file(state, id)))
    };
    assert_eq!(shown(&state), [true; 5]);

    kept_from_the_brain(&mut state, policy::DOC);

    assert_eq!(shown(&state), [false, true, true, false, true]);
    as_the_native_view(&state, tmp.path());
}

#[test]
fn a_type_kept_from_the_brain_takes_its_documents_and_none_whose_types_were_never_read() {
    let tmp = room();
    let mut state = State::default();
    let agents = top_folder(&mut state, "AGENTS", Some("robot"), None);
    let loose = marked_doc(&mut state, tmp.path(), Some(&["kanban-board/board"]));
    let in_agents = marked_doc(&mut state, tmp.path(), Some(&["kanban-board/board"]));
    state.docs.get_mut(&in_agents).unwrap().folder = Some(agents);
    let plain = marked_doc(&mut state, tmp.path(), Some(&[]));
    let unread = marked_doc(&mut state, tmp.path(), None);
    let all = [loose, in_agents, plain, unread];
    let shown = |state: &State| {
        let seen = drawn_for(state, tmp.path());
        all.map(|id| seen.shows(&seen_file(state, id)))
    };
    assert_eq!(shown(&state), [true; 4]);

    kept_from_the_brain(&mut state, "kanban-board/board");

    assert_eq!(shown(&state), [false, false, true, true]);
    as_the_native_view(&state, tmp.path());
}

#[test]
fn the_diary_follows_its_own_permission_even_while_something_is_kept_from_the_brain() {
    let tmp = room();
    let mut state = State::default();
    let common = doc(&mut state, tmp.path(), "common", None);
    let book = diary_book(&mut state, tmp.path(), None);
    kept_from_the_brain(&mut state, policy::DOC);

    let without = drawn_for(&state, tmp.path());
    let with = sight(&state, &diary_only()).in_the_brain(tmp.path(), &state);

    assert!(!without.shows(&seen_file(&state, book)));
    assert!(with.shows(&seen_file(&state, book)));
    assert!(!with.shows(&seen_file(&state, common)));
}

#[test]
fn an_id_the_state_does_not_know_such_as_a_tag_is_shown_beside_a_shown_node() {
    let state = State::default();

    let seen = sight(&state, &links_only());

    assert!(seen.shows("#home"));
    assert!(seen.shows("attachments/map-1a2b3c4d.png"));
}

#[test]
fn a_task_or_document_the_index_still_holds_but_the_state_lost_is_never_shown() {
    let state = State::default();

    let seen = sight(&state, &links_only());

    assert!(!seen.shows(&Ulid::generate().to_string()));
    assert!(!seen.shows("dev_a-7"));
}

#[test]
fn links_network_with_a_near_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();

    let got = ask(
        &state,
        tmp.path(),
        &links_only(),
        Method::LinksGetNetwork,
        json!({"near": 7}),
    );

    assert!(matches!(got, Err(Refused::Invalid)));
}

#[test]
fn links_network_without_a_brain_index_is_null() {
    let tmp = room();
    let state = State::default();

    let got = ask(
        &state,
        tmp.path(),
        &links_only(),
        Method::LinksGetNetwork,
        json!({}),
    )
    .unwrap();

    assert!(got.is_null());
}

fn lived_in(tmp: &Path) -> (Paths, State, TaskId, TaskId, String, Ulid) {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let home = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    store.append(Op::ListAdd { id: home, d }).unwrap();
    let mut add = |title: &str, tag: &str, list: Option<Ulid>| {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.tags = vec![tisty_core::model::Tag::new(tag).unwrap()];
        d.list = list;
        store.append(Op::TaskAdd { id, d }).unwrap();
        id
    };
    let reached = add("Reached", "yes", Some(home));
    let outside = add("Outside", "no", None);
    let body = "# Plans\n";
    let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said::of(body)),
        file: made.id.clone(),
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    let id = Ulid::generate();
    store.append(Op::DocAdd { id, d }).unwrap();
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    (paths, state, reached, outside, made.id, home)
}

#[test]
fn a_real_network_never_shows_a_node_outside_the_reach_and_keeps_the_tag_of_one_in_reach() {
    let tmp = room();
    let (paths, state, reached, outside, plans, home) = lived_in(tmp.path());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
    ]);

    let got = answer_in(&state, &paths, &record, Method::LinksGetNetwork, &json!({})).unwrap();

    let named: Vec<&str> = got["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap())
        .collect();
    assert!(named.contains(&reached.to_string().as_str()), "{named:?}");
    assert!(named.contains(&"#yes"), "{named:?}");
    assert!(!named.contains(&outside.to_string().as_str()));
    assert!(!named.contains(&plans.as_str()));
}

#[test]
fn a_real_network_starts_beside_what_was_touched_last_among_what_the_plugin_sees() {
    let tmp = room();
    let (paths, state, reached, _, _, home) = lived_in(tmp.path());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
    ]);

    let got = answer_in(&state, &paths, &record, Method::LinksGetNetwork, &json!({})).unwrap();

    let near =
        usize::try_from(got["near"].as_u64().expect("a network starts near a node")).unwrap();
    assert_eq!(got["nodes"][near]["id"], reached.to_string());
}

struct Walled {
    paths: Paths,
    state: State,
    record: Installed,
    notes: String,
    shared: String,
    secret: String,
    secret_title: &'static str,
    whole: TaskId,
    piece: TaskId,
    parent: TaskId,
}

fn walled(tmp: &Path) -> Walled {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let home = Ulid::generate();
    let d = ListAdd {
        name: "Casa".into(),
        order: "a0".into(),
        color: None,
    };
    store.append(Op::ListAdd { id: home, d }).unwrap();
    let mut folders = Vec::new();
    for _ in 0..2 {
        let id = Ulid::generate();
        let d = FolderAdd {
            name: "F".into(),
            order: "a0".into(),
            parent: None,
            icon: None,
            color: None,
            computer: None,
        };
        store.append(Op::FolderAdd { id, d }).unwrap();
        folders.push(id);
    }
    let (open, shut) = (folders[0], folders[1]);
    let mut add = |title: &str, list: Option<Ulid>, part_of: Option<TaskId>| {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.list = list;
        d.part_of = part_of;
        store.append(Op::TaskAdd { id, d }).unwrap();
        id
    };
    let parent = add("Hidden parent", None, None);
    let whole = add("Whole", Some(home), Some(parent));
    let piece = add("Hidden piece", None, Some(whole));
    let secret_title = "Hidden plans";
    let mut kept = |body: &str, folder: Ulid| {
        let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(tisty_core::event::Said::of(body)),
            file: made.id.clone(),
            order: "a0".into(),
            folder: Some(folder),
            page_of: None,
            task_of: None,
            edited: None,
        };
        store
            .append(Op::DocAdd {
                id: Ulid::generate(),
                d,
            })
            .unwrap();
        made.id
    };
    let shared = kept("# Shared ideas\n", open);
    let secret = kept(&format!("# {secret_title}\n"), shut);
    let notes = kept(
        &format!(
            "# Notes\n\n![a](tisty:doc/{shared})\n\n![b](tisty:doc/{secret})\n\nAs [[{secret_title}]] says, call {parent}.\n"
        ),
        open,
    );
    kept(&format!("# Later\n\n![n](tisty:doc/{notes})\n"), shut);
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
        grant("docs.read", Reach::Folder(open.to_string())),
    ]);
    Walled {
        paths,
        state,
        record,
        notes,
        shared,
        secret,
        secret_title,
        whole,
        piece,
        parent,
    }
}

fn card(w: &Walled, id: &str) -> Result<Value, Refused> {
    answer_in(
        &w.state,
        &w.paths,
        &w.record,
        Method::LinksGetCard,
        &json!({"id": id}),
    )
}

fn keys_of(said: &Value) -> Vec<&str> {
    let mut all: Vec<&str> = said
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    all.sort_unstable();
    all
}

fn no_key_with_an_underscore(said: &Value) {
    match said {
        Value::Object(all) => {
            for (key, one) in all {
                assert!(!key.contains('_'), "{key}");
                no_key_with_an_underscore(one);
            }
        }
        Value::Array(all) => all.iter().for_each(no_key_with_an_underscore),
        _ => {}
    }
}

#[test]
fn a_real_network_and_a_real_card_say_exactly_what_their_types_declare() {
    let tmp = room();
    let (paths, state, _, _, _, home) = lived_in(tmp.path());
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("tasks.read", Reach::List(home.to_string())),
    ]);
    let network = answer_in(&state, &paths, &record, Method::LinksGetNetwork, &json!({})).unwrap();
    let tmp = room();
    let w = walled(tmp.path());
    let said = card(&w, &w.notes).unwrap();

    let empty = tisty_plugin::calls::links::Network {
        nodes: Vec::new(),
        edges: Vec::new(),
        near: None,
        left_out: None,
        guessed: Vec::new(),
        groups: Vec::new(),
    };
    let bare = tisty_plugin::calls::links::LinkCard::bare(
        String::new(),
        tisty_plugin::calls::links::cards::NodeKind::Doc,
        String::new(),
        tisty_plugin::calls::links::cards::NodeState::Open,
    );
    assert_eq!(
        keys_of(&network),
        keys_of(&serde_json::to_value(empty).unwrap())
    );
    assert_eq!(
        keys_of(&said),
        keys_of(&serde_json::to_value(bare).unwrap())
    );
    assert!(!network["nodes"].as_array().unwrap().is_empty());
    for node in network["nodes"].as_array().unwrap() {
        assert_eq!(
            keys_of(node),
            ["day", "group", "id", "kind", "state", "title"]
        );
    }
    assert!(!said["cites"].as_array().unwrap().is_empty(), "{said}");
    no_key_with_an_underscore(&network);
    no_key_with_an_underscore(&said);
}

#[test]
fn links_card_without_an_id_or_with_one_that_is_not_text_is_invalid() {
    let tmp = room();
    let state = State::default();

    for args in [json!({}), json!({"id": 7}), json!({"id": null})] {
        let got = ask(
            &state,
            tmp.path(),
            &links_only(),
            Method::LinksGetCard,
            args,
        );
        assert!(matches!(got, Err(Refused::Invalid)));
    }
}

#[test]
fn links_card_on_a_task_or_document_outside_the_reach_is_denied() {
    let tmp = room();
    let w = walled(tmp.path());

    for id in [w.secret.clone(), w.parent.to_string(), w.piece.to_string()] {
        assert!(matches!(card(&w, &id), Err(Refused::Missing)), "{id}");
    }
}

#[test]
fn links_card_on_an_id_the_state_does_not_know_is_denied() {
    let tmp = room();
    let w = walled(tmp.path());

    assert!(matches!(
        card(&w, &Ulid::generate().to_string()),
        Err(Refused::Missing)
    ));
}

#[test]
fn links_card_without_a_brain_index_is_null() {
    let tmp = room();
    let mut state = State::default();
    let one = task(&mut state, "Moving", None);
    let record = holding(vec![
        grant("links.read", Reach::Everything),
        grant("tasks.read", Reach::Everything),
    ]);

    let got = ask(
        &state,
        tmp.path(),
        &record,
        Method::LinksGetCard,
        json!({"id": one.to_string()}),
    )
    .unwrap();

    assert!(got.is_null());
}

#[test]
fn a_real_document_card_names_what_it_cites_in_reach_and_nothing_outside_it() {
    let tmp = room();
    let w = walled(tmp.path());

    let got = card(&w, &w.notes).unwrap();

    let said = got.to_string();
    assert!(said.contains(&w.shared), "{said}");
    assert!(!said.contains(&w.secret), "{said}");
    assert!(!said.contains(w.secret_title), "{said}");
    assert!(!said.contains(&w.parent.to_string()), "{said}");
    assert!(!said.contains("Hidden parent"), "{said}");
}

#[test]
fn a_real_card_of_a_document_never_names_a_hidden_one_that_cites_it() {
    let tmp = room();
    let w = walled(tmp.path());

    let said = card(&w, &w.shared).unwrap().to_string();

    assert!(said.contains(&w.notes), "{said}");
    assert!(!said.contains(&w.secret), "{said}");
    assert!(!said.contains("Later"), "{said}");
}

#[test]
fn a_real_task_card_does_not_name_a_hidden_task_that_is_its_part_or_parent() {
    let tmp = room();
    let w = walled(tmp.path());

    let got = card(&w, &w.whole.to_string()).unwrap();

    assert_eq!(got["id"], w.whole.to_string());
    let said = got.to_string();
    assert!(!said.contains(&w.parent.to_string()), "{said}");
    assert!(!said.contains("Hidden parent"), "{said}");
    assert!(!said.contains(&w.piece.to_string()), "{said}");
    assert!(!said.contains("Hidden piece"), "{said}");
}

fn top_folder(state: &mut State, name: &str, icon: Option<&str>, parent: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: name.into(),
        order: "a0".into(),
        parent,
        icon: icon.map(str::to_owned),
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn agents_only() -> Installed {
    holding(vec![grant("docs.read", Reach::Root(Root::Agents))])
}

#[test]
fn the_agents_root_reach_brings_what_is_in_the_agents_folder_and_below_it() {
    let tmp = room();
    let mut state = State::default();
    let agents = top_folder(&mut state, "AGENTS", Some("robot"), None);
    let below = top_folder(&mut state, "Rules", None, Some(agents));
    let plain = top_folder(&mut state, "Notes", None, None);
    let lookalike = top_folder(&mut state, "AGENTS", None, None);
    let nested = top_folder(&mut state, "AGENTS", Some("robot"), Some(plain));
    let in_root = doc(&mut state, tmp.path(), "a", Some(agents));
    let in_below = doc(&mut state, tmp.path(), "b", Some(below));
    let page = doc_with(&mut state, tmp.path(), "p", None, Some(in_below), None);
    doc(&mut state, tmp.path(), "c", Some(plain));
    doc(&mut state, tmp.path(), "d", Some(lookalike));
    doc(&mut state, tmp.path(), "e", Some(nested));
    doc(&mut state, tmp.path(), "f", None);
    let found = ask(
        &state,
        tmp.path(),
        &agents_only(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();

    assert_eq!(
        ids(&found),
        sorted(vec![
            seen_file(&state, in_root),
            seen_file(&state, in_below),
            seen_file(&state, page)
        ])
    );
}

#[test]
fn the_agents_root_reach_reads_what_is_in_the_agents_folder_and_denies_the_rest() {
    let tmp = room();
    let mut state = State::default();
    let agents = top_folder(&mut state, "AGENTS", Some("robot"), None);
    let below = top_folder(&mut state, "Rules", None, Some(agents));
    let plain = top_folder(&mut state, "Notes", None, None);
    let lookalike = top_folder(&mut state, "AGENTS", None, None);
    let nested = top_folder(&mut state, "AGENTS", Some("robot"), Some(plain));
    let in_root = doc(&mut state, tmp.path(), "a", Some(agents));
    let in_below = doc(&mut state, tmp.path(), "b", Some(below));
    let page = doc_with(&mut state, tmp.path(), "p", None, Some(in_below), None);
    let outside = [plain, lookalike, nested].map(|at| doc(&mut state, tmp.path(), "x", Some(at)));
    let read = |id: Ulid| {
        ask(
            &state,
            tmp.path(),
            &agents_only(),
            Method::DocsGet,
            json!({"id": seen_file(&state, id)}),
        )
    };

    for reached in [in_root, in_below, page] {
        assert!(read(reached).is_ok());
    }
    for left_out in outside {
        assert_eq!(read(left_out), Err(Refused::Missing));
    }
}

fn agents_and_locked() -> Installed {
    holding(vec![
        grant("docs.read", Reach::Root(Root::Agents)),
        grant("docs.locked", Reach::Everything),
    ])
}

#[test]
fn docs_locked_opens_what_is_locked_in_the_agents_folder_and_nothing_locked_out_of_it() {
    let tmp = room();
    let mut state = State::default();
    let agents = top_folder(&mut state, "AGENTS", Some("robot"), None);
    let plain = top_folder(&mut state, "Notes", None, None);
    let shelf = top_folder(&mut state, "Shelf", None, None);
    let rule = doc(&mut state, tmp.path(), "rule", Some(agents));
    let noted = doc(&mut state, tmp.path(), "noted", Some(plain));
    let page = doc_with(&mut state, tmp.path(), "page", None, Some(noted), None);
    let loose = doc(&mut state, tmp.path(), "loose", None);
    let old = doc(&mut state, tmp.path(), "old", Some(plain));
    let shelved = doc(&mut state, tmp.path(), "shelved", Some(shelf));
    for id in [rule, noted, loose] {
        apply(&mut state, Op::DocLock { id });
    }
    apply(&mut state, Op::DocArchive { id: old });
    apply(&mut state, Op::FolderArchive { id: shelf });
    let read = |record: &Installed, id: Ulid| {
        let args = json!({"id": seen_file(&state, id)});
        ask(&state, tmp.path(), record, Method::DocsGet, args)
    };
    let listed = |record: &Installed, args: Value| {
        ids(&ask(&state, tmp.path(), record, Method::DocsList, args).unwrap())
    };

    assert_eq!(read(&agents_only(), rule), Err(Refused::Missing));
    assert!(listed(&agents_only(), json!({})).is_empty());

    assert!(read(&agents_and_locked(), rule).is_ok());
    assert_eq!(
        listed(&agents_and_locked(), json!({})),
        [seen_file(&state, rule)]
    );
    for out in [noted, page, loose, old, shelved] {
        assert_eq!(read(&agents_and_locked(), out), Err(Refused::Missing));
        assert!(read(&unlocked(), out).is_ok());
    }
    for at in [plain, shelf] {
        let there = json!({"folder": at.to_string()});
        assert!(listed(&agents_and_locked(), there).is_empty());
    }
}

#[test]
fn the_agents_root_reach_without_an_agents_folder_brings_an_empty_list() {
    let tmp = room();
    let mut state = State::default();
    let plain = top_folder(&mut state, "Notes", None, None);
    let lookalike = top_folder(&mut state, "AGENTS", None, None);
    doc(&mut state, tmp.path(), "a", Some(plain));
    doc(&mut state, tmp.path(), "b", Some(lookalike));

    let found = ask(
        &state,
        tmp.path(),
        &agents_only(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();

    assert!(ids(&found).is_empty());
}

fn diary_book(state: &mut State, docs: &Path, folder: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(docs.join(format!("{file}.md")), "book").unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said {
            diary: true,
            kinds: None,
            ..Default::default()
        }),
        file,
        order: "a0".into(),
        folder,
        page_of: None,
        task_of: None,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

fn private(kind: &str) -> Grant {
    grant("docs.private", Reach::Type(kind.to_owned()))
}

fn reading_type(kind: &str) -> Installed {
    Installed {
        provenance: Provenance::Listed,
        ..holding(vec![private(kind)])
    }
}

fn diary_only() -> Installed {
    reading_type("diary")
}

#[test]
fn the_diary_is_out_of_docs_read_for_everything_in_list_read_and_sight() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let book = diary_book(&mut state, tmp.path(), None);
    let page = doc_with(&mut state, tmp.path(), "month", None, Some(book), None);

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(ids(&listed), vec![seen_file(&state, ordinary)]);
    for hidden in [book, page] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &everything(),
                Method::DocsGet,
                json!({"id": seen_file(&state, hidden)})
            ),
            Err(Refused::Missing)
        );
    }
    let seen = sight(&state, &everything());
    assert!(seen.shows(&seen_file(&state, ordinary)));
    assert!(!seen.shows(&seen_file(&state, book)));
    assert!(!seen.shows(&seen_file(&state, page)));
}

#[test]
fn the_type_of_the_diary_brings_only_the_diary_book_and_its_pages() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let book = diary_book(&mut state, tmp.path(), None);
    let page = doc_with(&mut state, tmp.path(), "month", None, Some(book), None);

    let listed = ask(
        &state,
        tmp.path(),
        &diary_only(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&listed),
        sorted(vec![seen_file(&state, book), seen_file(&state, page)])
    );
    for shown in [book, page] {
        assert!(
            ask(
                &state,
                tmp.path(),
                &diary_only(),
                Method::DocsGet,
                json!({"id": seen_file(&state, shown)})
            )
            .is_ok()
        );
    }
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &diary_only(),
            Method::DocsGet,
            json!({"id": seen_file(&state, ordinary)})
        ),
        Err(Refused::Missing)
    );
    let seen = sight(&state, &diary_only());
    assert!(seen.shows(&seen_file(&state, book)));
    assert!(seen.shows(&seen_file(&state, page)));
    assert!(!seen.shows(&seen_file(&state, ordinary)));
}

#[test]
fn a_folder_reach_of_the_folder_holding_the_diary_does_not_see_it() {
    let tmp = room();
    let mut state = State::default();
    let shelf = folder(&mut state, None);
    let ordinary = doc(&mut state, tmp.path(), "plain", Some(shelf));
    let book = diary_book(&mut state, tmp.path(), Some(shelf));
    let page = doc_with(
        &mut state,
        tmp.path(),
        "month",
        Some(shelf),
        Some(book),
        None,
    );
    let by_folder = holding(vec![grant("docs.read", Reach::Folder(shelf.to_string()))]);

    let listed = ask(&state, tmp.path(), &by_folder, Method::DocsList, json!({})).unwrap();
    assert_eq!(ids(&listed), vec![seen_file(&state, ordinary)]);
    for hidden in [book, page] {
        assert_eq!(
            ask(
                &state,
                tmp.path(),
                &by_folder,
                Method::DocsGet,
                json!({"id": seen_file(&state, hidden)})
            ),
            Err(Refused::Missing)
        );
    }
    let seen = sight(&state, &by_folder);
    assert!(!seen.shows(&seen_file(&state, book)));
    assert!(!seen.shows(&seen_file(&state, page)));
}

struct Diaried {
    paths: Paths,
    state: State,
    notes: String,
    shared: String,
    book: String,
    page: String,
}

fn diaried(tmp: &Path) -> Diaried {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    let device = tisty_core::DeviceId("dev_a".into());
    let mut store = tisty_core::Store::open(paths.store(), device.clone()).unwrap();
    let mut kept = |body: &str, diary: bool, page_of: Option<Ulid>| {
        let made = tisty_core::docs::create(&paths.docs(), &device, body).unwrap();
        let id = Ulid::generate();
        let d = DocAdd {
            step_of: None,
            wrote: None,
            guest: false,
            sown: false,
            made: None,
            by: None,
            said: Some(tisty_core::event::Said {
                diary,
                ..tisty_core::event::Said::of(body)
            }),
            file: made.id.clone(),
            order: "a0".into(),
            folder: None,
            page_of,
            task_of: None,
            edited: None,
        };
        store.append(Op::DocAdd { id, d }).unwrap();
        (id, made.id)
    };
    let (book_id, book) = kept("# Diary\n", true, None);
    let (_, page) = kept("# December mornings\n", false, Some(book_id));
    let (_, shared) = kept("# Shared ideas\n", false, None);
    let (_, notes) = kept(
        &format!(
            "# Notes\n\n![a](tisty:doc/{shared})\n\n![b](tisty:doc/{page})\n\n![c](tisty:doc/{book})\n\nAs [[December mornings]] says.\n"
        ),
        false,
        None,
    );
    tisty_core::links::kept_up(&paths, tisty_core::links::Round::Starting).unwrap();
    let state = State::replay(&tisty_core::store::read_all(paths.store()).unwrap());
    Diaried {
        paths,
        state,
        notes,
        shared,
        book,
        page,
    }
}

fn broad() -> Installed {
    holding(vec![
        grant("links.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
    ])
}

#[test]
fn a_real_card_of_the_diary_book_or_its_page_is_denied_under_a_broad_reach() {
    let tmp = room();
    let d = diaried(tmp.path());

    for id in [&d.book, &d.page] {
        let got = answer_in(
            &d.state,
            &d.paths,
            &broad(),
            Method::LinksGetCard,
            &json!({"id": id}),
        );
        assert!(matches!(got, Err(Refused::Missing)), "{id}");
    }
}

#[test]
fn a_real_card_of_a_document_citing_the_diary_does_not_name_it_under_a_broad_reach() {
    let tmp = room();
    let d = diaried(tmp.path());

    let got = answer_in(
        &d.state,
        &d.paths,
        &broad(),
        Method::LinksGetCard,
        &json!({"id": d.notes}),
    )
    .unwrap();

    let said = got.to_string();
    assert!(said.contains(&d.shared), "{said}");
    assert!(!said.contains(&d.book), "{said}");
    assert!(!said.contains(&d.page), "{said}");
    assert!(!said.contains("December mornings"), "{said}");
}

#[test]
fn a_real_card_names_the_diary_page_it_cites_once_the_diary_is_in_reach() {
    let tmp = room();
    let d = diaried(tmp.path());
    let with_diary = Installed {
        provenance: Provenance::Listed,
        ..holding(vec![
            grant("links.read", Reach::Everything),
            grant("docs.read", Reach::Everything),
            private("diary"),
        ])
    };

    let page = answer_in(
        &d.state,
        &d.paths,
        &with_diary,
        Method::LinksGetCard,
        &json!({"id": d.page}),
    )
    .unwrap();
    assert!(!page.is_null());
    let said = answer_in(
        &d.state,
        &d.paths,
        &with_diary,
        Method::LinksGetCard,
        &json!({"id": d.notes}),
    )
    .unwrap()
    .to_string();
    assert!(said.contains(&d.page), "{said}");
}

fn opened_session(tmp: &Path) -> Mutex<crate::Session> {
    let paths = Paths::new(tmp.join("data"), tmp.join("config"));
    std::fs::create_dir_all(paths.docs()).unwrap();
    Mutex::new(crate::Session::at(paths).unwrap())
}

fn filed(session: &Mutex<crate::Session>, body: &str) -> String {
    let mut now = session.lock().unwrap();
    let made = tisty_core::docs::create(&now.paths.docs(), &now.config.device_id, body).unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: None,
        file: made.id.clone(),
        order: made.id.clone(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    now.commit(Op::DocAdd {
        id: Ulid::generate(),
        d,
    })
    .unwrap();
    made.id
}

fn saving(session: &Mutex<crate::Session>, file: &str, body: &str) -> bool {
    crate::answers::laying::saved(session, file.to_owned(), body.to_owned(), None, None, None)
        .is_ok()
}

#[test]
fn a_plugin_runs_at_most_its_share_of_calls_and_all_together_at_most_the_bridge_s() {
    let calls = Calls::default();

    let mine: Vec<Ticket> = (0..MOST_RUNNING_EACH)
        .map(|n| calls.begin("one-plugin", &format!("c{n}")).unwrap())
        .collect();
    assert_eq!(calls.begin("one-plugin", "more").err(), Some(Refused::Busy));
    let others: Vec<Ticket> = (MOST_RUNNING_EACH..MOST_RUNNING)
        .map(|n| calls.begin(&format!("plugin-{}", n % 7), &format!("c{n}")))
        .filter_map(Result::ok)
        .collect();
    assert_eq!(calls.running(), MOST_RUNNING.min(mine.len() + others.len()));
    if calls.running() == MOST_RUNNING {
        assert_eq!(calls.begin("fresh-plugin", "c").err(), Some(Refused::Busy));
    }
    drop(mine);
    assert!(calls.begin("one-plugin", "again").is_ok());
}

#[test]
fn a_call_token_must_be_short_and_not_already_running() {
    let calls = Calls::default();
    let _first = calls.begin("one-plugin", "same").unwrap();

    assert_eq!(
        calls.begin("one-plugin", "same").err(),
        Some(Refused::Invalid)
    );
    assert_eq!(calls.begin("one-plugin", "").err(), Some(Refused::Invalid));
    assert_eq!(
        calls.begin("one-plugin", &"x".repeat(65)).err(),
        Some(Refused::Invalid)
    );
    assert!(calls.begin("other-plugin", "same").is_ok());
}

#[test]
fn cancelling_stops_only_that_call_and_its_place_comes_back_when_it_ends() {
    let tmp = room();
    let session = opened_session(tmp.path());
    filed(&session, "# One");
    let calls = Calls::default();
    let stopped = calls.begin("kanban-board", "a").unwrap();
    let running = calls.begin("kanban-board", "b").unwrap();

    calls.cancel("kanban-board", "a");
    calls.cancel("kanban-board", "unknown");
    calls.cancel("other-plugin", "b");

    assert!(stopped.stopped());
    assert!(!running.stopped());
    let asked = |ticket: &Ticket| {
        call_until(
            &session,
            &everything(),
            Method::DocsList,
            &json!({}),
            &|| ticket.stopped(),
        )
    };
    assert_eq!(asked(&stopped), Err(Refused::Cancelled.into()));
    assert!(asked(&running).is_ok());
    drop((stopped, running));
    assert_eq!(calls.running(), 0);
}

#[test]
fn a_call_plans_with_the_session_free_and_lets_go_of_its_snapshot_before_it_reads() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let file = filed(&session, "# Notes");
    filed(&session, "# Other");
    let seen = std::cell::RefCell::new(Vec::new());
    let saved_meanwhile = std::cell::Cell::new(false);

    let got = call_until(
        &session,
        &everything(),
        Method::DocsList,
        &json!({}),
        &|| {
            let now = session
                .try_lock()
                .expect("the session is free while a plugin call runs");
            seen.borrow_mut().push(Arc::strong_count(&now.state));
            drop(now);
            if !saved_meanwhile.get() {
                saved_meanwhile.set(saving(&session, &file, "# Notes\n\nWritten meanwhile."));
            }
            false
        },
    );

    assert!(got.is_ok());
    assert!(
        saved_meanwhile.get(),
        "a document saves while a plugin call plans"
    );
    let seen = seen.into_inner();
    assert_eq!(seen.first(), Some(&2), "{seen:?}");
    assert_eq!(
        seen.last(),
        Some(&1),
        "the snapshot is let go before the files are read: {seen:?}"
    );
    let body = std::fs::read_to_string(
        session
            .lock()
            .unwrap()
            .paths
            .docs()
            .join(format!("{file}.md")),
    )
    .unwrap();
    assert!(body.contains("Written meanwhile."), "{body}");
}

#[test]
fn a_document_saves_while_the_bridge_is_full_of_parked_calls_and_one_more_call_is_busy() {
    let tmp = room();
    let session = Arc::new(opened_session(tmp.path()));
    let file = filed(&session, "# Notes");
    let calls = Arc::new(Calls::default());
    let (parked, all_parked) = std::sync::mpsc::channel::<()>();
    let gate = Arc::new(std::sync::Barrier::new(MOST_RUNNING + 1));
    let workers: Vec<_> = (0..MOST_RUNNING)
        .map(|n| {
            let (session, calls, gate, parked) = (
                Arc::clone(&session),
                Arc::clone(&calls),
                Arc::clone(&gate),
                parked.clone(),
            );
            let plugin = format!("plugin-{}", n / MOST_RUNNING_EACH);
            let ticket = calls.begin(&plugin, &format!("c{n}")).unwrap();
            std::thread::spawn(move || {
                let once = std::sync::Once::new();
                call_until(
                    &session,
                    &everything(),
                    Method::DocsList,
                    &json!({}),
                    &|| {
                        once.call_once(|| {
                            parked.send(()).unwrap();
                            gate.wait();
                        });
                        ticket.stopped()
                    },
                )
            })
        })
        .collect();
    for _ in 0..MOST_RUNNING {
        all_parked.recv().unwrap();
    }

    assert!(
        session.try_lock().is_ok(),
        "no parked call holds the session"
    );
    assert!(saving(&session, &file, "# Notes\n\nSaved under load."));
    assert_eq!(
        calls.begin("plugin-0", "one-more").err(),
        Some(Refused::Busy)
    );
    assert_eq!(
        calls.begin("fresh-plugin", "one-more").err(),
        Some(Refused::Busy)
    );

    gate.wait();
    for worker in workers {
        assert!(worker.join().unwrap().is_ok());
    }
}

fn ideas_sheet(state: &mut State, docs: &Path) -> Ulid {
    let id = Ulid::generate();
    let file = format!("dev_a-{}", state.docs.len() + 1);
    std::fs::write(
        docs.join(format!("{file}.md")),
        "---\nview: notes\nbrainstorm: on\n---\n\n# Ideas\n",
    )
    .unwrap();
    let d = DocAdd {
        step_of: None,
        wrote: None,
        guest: false,
        sown: false,
        made: None,
        by: None,
        said: Some(tisty_core::event::Said {
            brainstorm: true,
            ..Default::default()
        }),
        file,
        order: "a0".into(),
        folder: None,
        page_of: None,
        task_of: None,
        edited: None,
    };
    apply(state, Op::DocAdd { id, d });
    id
}

// Ideas is a document like any other to a plugin: a broad reach lists it, reads it and sees it.
#[test]
fn the_ideas_sheet_is_in_docs_read_for_everything_in_list_read_and_sight() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let sheet = ideas_sheet(&mut state, tmp.path());

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(
        ids(&listed),
        sorted(vec![seen_file(&state, ordinary), seen_file(&state, sheet)])
    );
    let read = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsGet,
        json!({"id": seen_file(&state, sheet)}),
    )
    .unwrap();
    assert!(read.to_string().contains("brainstorm: on"), "{read}");
    assert!(sight(&state, &everything()).shows(&seen_file(&state, sheet)));
    assert!(
        ask(
            &state,
            tmp.path(),
            &diary_only(),
            Method::DocsGet,
            json!({"id": seen_file(&state, sheet)})
        )
        .is_err(),
        "the diary's own reach does not hold Ideas"
    );
}

// What the person lets agents read is not what plugins reach: the diary opened to agents stays out of a broad reach.
#[test]
fn the_diary_opened_to_agents_stays_out_of_a_broad_reach() {
    let tmp = room();
    let mut state = State::default();
    let book = diary_book(&mut state, tmp.path(), None);
    apply(&mut state, Op::DiaryAgents { open: true });
    assert!(state.diary_open);

    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            json!({"id": seen_file(&state, book)})
        ),
        Err(Refused::Missing)
    );
    assert!(!sight(&state, &everything()).shows(&seen_file(&state, book)));
}

#[test]
fn wsl_list_without_the_grant_is_denied() {
    let state = State::default();
    assert_eq!(
        ask(
            &state,
            Path::new("."),
            &everything(),
            Method::PlatformListWsl,
            json!({})
        ),
        Err(lacking("platform.wsl", tisty_plugin::calls::Ask::Never))
    );
    assert!(matches!(
        plan(&state, &everything(), Method::PlatformListWsl, &json!({})),
        Err(Refused::Lacks(_))
    ));
}

#[test]
fn wsl_list_with_the_grant_plans_the_distros() {
    let state = State::default();
    let mut record = holding(vec![grant("platform.wsl", Reach::Everything)]);
    record.provenance = Provenance::Reviewed;
    assert!(matches!(
        plan(&state, &record, Method::PlatformListWsl, &json!({})),
        Ok(Planned::Distros)
    ));
    assert!(
        ask(
            &state,
            Path::new("."),
            &record,
            Method::PlatformListWsl,
            json!({})
        )
        .unwrap()["items"]
            .is_array()
    );
}

#[test]
fn wsl_list_granted_above_the_ceiling_is_denied() {
    let state = State::default();
    let record = holding(vec![grant("platform.wsl", Reach::Everything)]);
    assert!(matches!(
        plan(&state, &record, Method::PlatformListWsl, &json!({})),
        Err(Refused::Lacks(_))
    ));
}

fn linked_holder(provenance: Provenance, approved: &[&str]) -> Installed {
    let mut record = holding(vec![grant("linked.read", Reach::Everything)]);
    record.provenance = provenance;
    record.linked = approved.iter().map(|one| (*one).to_owned()).collect();
    record
}

#[test]
fn linked_methods_without_the_grant_are_denied() {
    let state = State::default();
    for method in [Method::LinkedList, Method::LinkedGet] {
        assert!(matches!(
            plan(&state, &everything(), method, &json!({"path": "a"})),
            Err(Refused::Lacks(_))
        ));
    }
}

#[test]
fn linked_methods_granted_above_the_ceiling_are_denied() {
    let state = State::default();
    for provenance in [Provenance::Loose, Provenance::Listed] {
        let record = linked_holder(provenance, &["{home}/a/**"]);
        for method in [Method::LinkedList, Method::LinkedGet] {
            assert!(matches!(
                plan(&state, &record, method, &json!({"path": "a"})),
                Err(Refused::Lacks(_))
            ));
        }
    }
}

#[test]
fn linked_methods_with_the_grant_and_a_reviewed_plugin_are_planned() {
    let state = State::default();
    for provenance in [Provenance::Reviewed, Provenance::ReviewedToChangeTisty] {
        let record = linked_holder(provenance, &["{home}/a/**"]);
        assert!(matches!(
            plan(&state, &record, Method::LinkedList, &json!({})),
            Ok(Planned::LinkedList(approved)) if approved == ["{home}/a/**"]
        ));
        assert!(matches!(
            plan(&state, &record, Method::LinkedGet, &json!({"path": "x.md"})),
            Ok(Planned::LinkedGet(approved, path)) if approved == ["{home}/a/**"] && path == "x.md"
        ));
    }
}

#[test]
fn linked_get_without_a_path_is_invalid() {
    let state = State::default();
    let record = linked_holder(Provenance::Reviewed, &["{home}/a/**"]);
    assert!(matches!(
        plan(&state, &record, Method::LinkedGet, &json!({})),
        Err(Refused::Invalid)
    ));
    assert!(matches!(
        plan(&state, &record, Method::LinkedGet, &json!({"path": 3})),
        Err(Refused::Invalid)
    ));
}

#[test]
fn linked_list_with_nothing_approved_brings_no_files() {
    let state = State::default();
    let record = linked_holder(Provenance::Reviewed, &[]);
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    assert_eq!(
        answer_in(&state, &paths, &record, Method::LinkedList, &json!({})).unwrap(),
        json!({"items": [], "more": false})
    );
}

fn status_holder(provenance: Provenance, held: &str, approved: &[&str]) -> Installed {
    let mut record = holding(vec![grant(held, Reach::Everything)]);
    record.provenance = provenance;
    record.linked = approved.iter().map(|one| (*one).to_owned()).collect();
    record
}

#[test]
fn linked_check_without_any_grant_is_denied() {
    let state = State::default();
    assert!(matches!(
        plan(&state, &everything(), Method::LinkedCheck, &json!({})),
        Err(Refused::Lacks(_))
    ));
}

#[test]
fn linked_check_is_opened_by_linked_status_for_a_loose_or_a_listed_plugin() {
    let state = State::default();
    for provenance in [Provenance::Loose, Provenance::Listed] {
        let record = status_holder(provenance, "linked.status", &["{home}/a/**"]);
        assert!(matches!(
            plan(&state, &record, Method::LinkedCheck, &json!({})),
            Ok(Planned::LinkedCheck(..))
        ));
    }
}

#[test]
fn linked_check_with_a_path_that_is_not_a_string_is_invalid() {
    let state = State::default();
    let record = status_holder(Provenance::Reviewed, "linked.status", &["{home}/a/**"]);
    for path in [json!(3), json!(true), json!(["x"]), json!({})] {
        assert!(matches!(
            plan(&state, &record, Method::LinkedCheck, &json!({"path": path})),
            Err(Refused::Invalid)
        ));
    }
}

#[test]
fn linked_check_with_the_grant_is_planned_with_the_record_id_and_approved_patterns() {
    let state = State::default();
    let record = status_holder(Provenance::Reviewed, "linked.status", &["{home}/a/**"]);
    assert!(matches!(
        plan(&state, &record, Method::LinkedCheck, &json!({})),
        Ok(Planned::LinkedCheck(id, approved, None))
            if id == "kanban-board" && approved == ["{home}/a/**"]
    ));
    assert!(matches!(
        plan(&state, &record, Method::LinkedCheck, &json!({"path": "{home}/a/x.md"})),
        Ok(Planned::LinkedCheck(id, approved, Some(path)))
            if id == "kanban-board" && approved == ["{home}/a/**"] && path == "{home}/a/x.md"
    ));
}

#[test]
fn a_linked_method_given_what_it_does_not_take_is_invalid_and_says_which() {
    let state = State::default();
    let record = linked_holder(Provenance::Reviewed, &["{home}/a/**"]);
    for (method, args) in [
        (Method::LinkedList, json!({"after": "x"})),
        (
            Method::LinkedGet,
            json!({"path": "{home}/a/x.md", "after": "x"}),
        ),
        (Method::LinkedCheck, json!({"after": "x"})),
        (Method::LinkedAsk, json!({"after": "x"})),
    ] {
        let fault =
            plan_until(&state, Path::new(""), &record, method, &args, &|| false).unwrap_err();
        assert_eq!(fault, Fault::invalid("after"), "{method:?}");
    }
}

#[test]
fn linked_read_opens_the_check_and_linked_status_does_not_open_the_reading() {
    let state = State::default();
    let reader = status_holder(Provenance::Reviewed, "linked.read", &["{home}/a/**"]);
    let watcher = status_holder(Provenance::Reviewed, "linked.status", &["{home}/a/**"]);
    assert!(matches!(
        plan(&state, &reader, Method::LinkedCheck, &json!({})),
        Ok(Planned::LinkedCheck(..))
    ));
    for method in [Method::LinkedList, Method::LinkedGet] {
        assert!(matches!(
            plan(&state, &watcher, method, &json!({"path": "a"})),
            Err(Refused::Lacks(_))
        ));
    }
}

#[test]
fn linked_ask_without_any_linked_permission_is_denied() {
    let state = State::default();
    assert!(matches!(
        plan(&state, &everything(), Method::LinkedAsk, &json!({})),
        Err(Refused::Lacks(_))
    ));
    assert!(matches!(
        plan(&state, &holding(Vec::new()), Method::LinkedAsk, &json!({})),
        Err(Refused::Lacks(_))
    ));
}

#[test]
fn linked_ask_with_linked_status_alone_is_planned_for_a_loose_plugin() {
    let state = State::default();
    let record = status_holder(Provenance::Loose, "linked.status", &["{home}/a/**"]);

    assert!(matches!(
        plan(&state, &record, Method::LinkedAsk, &json!({})),
        Ok(Planned::LinkedAsk(one, None)) if one.id == "kanban-board"
    ));
}

#[test]
fn linked_ask_is_planned_with_the_patterns_asked() {
    let state = State::default();
    let record = status_holder(Provenance::Reviewed, "linked.read", &[]);

    assert!(matches!(
        plan(&state, &record, Method::LinkedAsk, &json!({"patterns": ["{home}/a/**"]})),
        Ok(Planned::LinkedAsk(_, Some(asked))) if asked == ["{home}/a/**"]
    ));
}

#[test]
fn linked_ask_with_patterns_that_are_not_strings_is_invalid() {
    let state = State::default();
    let record = status_holder(Provenance::Loose, "linked.status", &[]);
    for patterns in [json!("x"), json!([3]), json!({})] {
        assert!(matches!(
            plan(
                &state,
                &record,
                Method::LinkedAsk,
                &json!({"patterns": patterns})
            ),
            Err(Refused::Invalid)
        ));
    }
}

const ASKING: &str = r#"{"id":"kanban-board","name":"Kanban","version":"1.0.0","api":"1.0.0",
    "description":"A board.","author":{"name":"Ana","url":"https://example.com"},"repository":"https://example.com/kanban","license":"MIT","tisty":">=1.0.0","platforms":["windows","macos","linux"],
    "permissions":[{"id":"linked.status","why":"It needs it.","required":false}],
    "contributes":{},
    "linked":["{home}/.claude/skills/**","{home}/.claude/CLAUDE.md","{wsl}/.codex/skills/*"]}"#;

fn installed_asking(paths: &Paths, approved: &[&str]) -> Installed {
    let folder = paths.plugins().join("addons").join("kanban-board");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.json"), ASKING).unwrap();
    std::fs::write(folder.join("app.js"), b"x").unwrap();
    let contents = BTreeMap::from([
        ("manifest.json".to_owned(), ASKING.as_bytes().to_vec()),
        ("app.js".to_owned(), b"x".to_vec()),
    ]);
    let mut record = status_holder(Provenance::Loose, "linked.status", approved);
    record.print = tisty_plugin::package::Package::from_contents(contents)
        .unwrap()
        .print();
    record
}

#[test]
fn linked_ask_answers_the_targets_the_manifest_names_with_a_place_here() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let record = installed_asking(&paths, &["{home}/.claude/CLAUDE.md"]);
    let home = Current.home().unwrap();

    let got = answer_in(
        &State::default(),
        &paths,
        &record,
        Method::LinkedAsk,
        &json!({}),
    )
    .unwrap();

    let skills = home.join(".claude").join("skills").join("**");
    let notes = home.join(".claude").join("CLAUDE.md");
    assert_eq!(
        got,
        json!([
            {"pattern": "{home}/.claude/skills/**", "at": skills.to_string_lossy(), "approved": false, "inside": []},
            {"pattern": "{home}/.claude/CLAUDE.md", "at": notes.to_string_lossy(), "approved": true, "inside": []},
        ])
    );
}

#[test]
fn linked_ask_for_one_pattern_answers_only_that_one() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let record = installed_asking(&paths, &[]);

    let got = answer_in(
        &State::default(),
        &paths,
        &record,
        Method::LinkedAsk,
        &json!({"patterns": ["{home}/.claude/CLAUDE.md"]}),
    )
    .unwrap();

    assert_eq!(got.as_array().unwrap().len(), 1);
    assert_eq!(got[0]["pattern"], "{home}/.claude/CLAUDE.md");
}

#[test]
fn linked_ask_for_a_pattern_the_manifest_does_not_name_is_invalid() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let record = installed_asking(&paths, &[]);

    let got = answer_in(
        &State::default(),
        &paths,
        &record,
        Method::LinkedAsk,
        &json!({"patterns": ["{home}/.ssh/**"]}),
    );

    assert_eq!(got, Err(Refused::Invalid));
}

#[test]
fn linked_ask_fails_when_the_package_on_disk_no_longer_matches_the_record() {
    let tmp = room();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let record = installed_asking(&paths, &[]);
    let folder = paths.plugins().join("addons").join("kanban-board");
    std::fs::write(folder.join("app.js"), b"tampered").unwrap();

    let got = answer_in(
        &State::default(),
        &paths,
        &record,
        Method::LinkedAsk,
        &json!({}),
    );

    assert_eq!(got, Err(Refused::Failed));
}

#[path = "plugin_cancel_test.rs"]
mod cancelling;

#[test]
fn sync_status_tells_how_and_when_and_nothing_of_where_or_whose() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let record = holding(vec![grant("sync.read", Reach::Everything)]);
    let ask =
        |record: &Installed| call_until(&session, record, Method::SyncCheck, &json!({}), &|| false);

    assert_eq!(
        ask(&everything()),
        Err(lacking("sync.read", tisty_plugin::calls::Ask::Never).into())
    );
    assert_eq!(ask(&record), Ok(json!({"mode": "off", "lastAt": null})));

    let at: jiff::Timestamp = "2026-12-20T15:00:00Z".parse().unwrap();
    {
        let mut now = session.lock().unwrap();
        now.config.synced_at = Some(at);
    }
    assert_eq!(
        ask(&record),
        Ok(json!({"mode": "off", "lastAt": null})),
        "a place let go of says nothing of when it was used"
    );
    let folder = tmp.path().join("shared-by-mario");
    std::fs::create_dir_all(&folder).unwrap();
    {
        let mut now = session.lock().unwrap();
        now.config.sync = Some(tisty_core::config::Sync::Folder(folder));
    }
    let said = ask(&record).unwrap();
    assert_eq!(said, json!({"mode": "folder", "lastAt": at.to_string()}));

    {
        let mut now = session.lock().unwrap();
        now.config.sync = Some(tisty_core::config::Sync::Cloud(
            serde_json::from_value(json!({
                "provider": "google",
                "account": "1234",
                "email": "someone@example.com",
            }))
            .unwrap(),
        ));
    }
    assert_eq!(
        ask(&record),
        Ok(json!({"mode": "cloud", "lastAt": at.to_string()}))
    );
}

#[test]
fn a_permission_turned_off_holds_for_the_next_call_and_a_closed_plugin_is_not_opened_by_it() {
    let hosts = Reach::Hosts(vec!["api.example.com".to_owned()]);
    let mut record = holding(vec![grant("network.fetch", hosts)]);
    record.provenance = Provenance::Reviewed;
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    let state = State::default();
    let ask = || {
        let held = approved.record(&record.id).unwrap();
        let args = json!({"url": "https://api.example.com/"});
        plan(&state, &held, Method::NetworkFetch, &args).map(|_| ())
    };
    assert_eq!(ask(), Ok(()));

    let mut off = record.clone();
    off.granted.clear();
    approved.renew(off);
    assert_eq!(
        ask(),
        Err(lacking("network.fetch", tisty_plugin::calls::Ask::Settings))
    );

    approved.close(&record.id);
    approved.renew(record.clone());
    assert!(approved.record(&record.id).is_none());
}

#[test]
fn a_write_sees_what_was_written_beside_it_and_the_session_holds_it_after() {
    use tisty_core::event::{DeviceKind, TaskAdd};
    let tmp = room();
    let session = opened_session(tmp.path());
    let agent = tisty_core::DeviceId("dev_agent".into());
    let paths = {
        let mut now = session.lock().unwrap();
        now.config.agent_id = Some(agent.clone());
        now.paths.clone()
    };
    let task = Ulid::generate();
    let mut beside = tisty_core::Store::open(paths.store(), agent.clone()).unwrap();
    beside
        .append(Op::DeviceJoin {
            d: agent.clone(),
            k: Some(DeviceKind::Agent),
            p: None,
        })
        .unwrap();
    beside
        .append(Op::TaskAdd {
            id: task,
            d: TaskAdd::new("filed a moment ago", "a0"),
        })
        .unwrap();
    let mut record = everything();
    let mut grant = record.granted[0].clone();
    grant.id = "tasks.write".into();
    grant.reach = Reach::Everything;
    grant.within = None;
    record.declared.push(grant.clone());
    record.granted.push(grant);
    let free = std::cell::Cell::new(false);

    let said = call_until(
        &session,
        &record,
        Method::TasksAddNote,
        &json!({"task": task.to_string(), "text": "from the board"}),
        &|| {
            free.set(session.try_lock().is_ok());
            false
        },
    );

    assert!(free.get(), "the session is free while a plugin writes");
    let now = session.lock().unwrap();
    let entry = now.state.tasks[&task].log.last().unwrap();
    assert_eq!(said, Ok(json!({"id": entry.id.to_string()})));
    assert_eq!(entry.body, "from the board");
}

fn told_after_the_cut(state: &mut State, kind: &str, word: Value) {
    state.apply(&Event::new(
        DeviceId("dev_a".into()),
        tisty_core::api::documents::policy::POLICY_FROM + jiff::SignedDuration::from_hours(1),
        Op::DocPolicy(tisty_core::api::documents::policy::Declared {
            kind: kind.into(),
            d: tisty_core::api::documents::policy::Word::from(word),
        }),
    ));
}

// The person's word on plugins rules the bridge: Ideas hidden from them leaves every listing, read and sight.
#[test]
fn ideas_the_policy_hides_from_plugins_is_out_of_every_reach() {
    let tmp = room();
    let mut state = State::default();
    let ordinary = doc(&mut state, tmp.path(), "plain", None);
    let sheet = ideas_sheet(&mut state, tmp.path());
    told_after_the_cut(&mut state, "ideas", json!({ "plugins": "hidden" }));

    let listed = ask(
        &state,
        tmp.path(),
        &everything(),
        Method::DocsList,
        json!({}),
    )
    .unwrap();
    assert_eq!(ids(&listed), vec![seen_file(&state, ordinary)]);
    assert_eq!(
        ask(
            &state,
            tmp.path(),
            &everything(),
            Method::DocsGet,
            json!({"id": seen_file(&state, sheet)})
        ),
        Err(Refused::Missing)
    );
    assert!(!sight(&state, &everything()).shows(&seen_file(&state, sheet)));
}

// Before its cut a word on a policy decides nothing, so Ideas stays where a broad reach finds it.
#[test]
fn a_word_on_plugins_dated_before_the_cut_changes_no_reach() {
    let tmp = room();
    let mut state = State::default();
    let sheet = ideas_sheet(&mut state, tmp.path());
    apply(
        &mut state,
        Op::DocPolicy(tisty_core::api::documents::policy::Declared {
            kind: "ideas".into(),
            d: tisty_core::api::documents::policy::Word::from(json!({ "plugins": "hidden" })),
        }),
    );
    assert!(sight(&state, &everything()).shows(&seen_file(&state, sheet)));
}

#[test]
fn a_call_under_way_ends_when_the_second_permission_it_needs_is_taken_back() {
    let given = |ids: &[&str]| {
        let all = ids.iter().map(|id| grant(id, Reach::Everything));
        holding(all.collect())
    };
    let record = given(&["agents.read", "docs.read"]);
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    assert!(approved.stands(&record, Method::AgentsList));

    approved.renew(given(&["agents.read"]));

    assert!(!approved.stands(&record, Method::AgentsList));
}

#[test]
fn a_call_under_way_stands_only_while_what_let_it_in_is_as_it_was() {
    let hosts = |one: &str| Reach::Hosts(vec![one.to_owned()]);
    let mut record = holding(vec![grant("network.fetch", hosts("api.example.com"))]);
    record.provenance = Provenance::Reviewed;
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    let stands = || approved.stands(&record, Method::NetworkFetch);
    assert!(stands());

    let mut more = record.clone();
    more.granted.push(grant("tasks.read", Reach::Everything));
    approved.renew(more);
    assert!(
        stands(),
        "another permission turned on changes nothing of it"
    );

    let mut elsewhere = record.clone();
    elsewhere.granted = vec![grant("network.fetch", hosts("other.example.com"))];
    approved.renew(elsewhere);
    assert!(
        !stands(),
        "the host it was let in for is no longer approved"
    );

    let mut off = record.clone();
    off.granted.clear();
    approved.renew(off);
    assert!(!stands());

    approved.renew(record.clone());
    assert!(stands());
    approved.close(&record.id);
    assert!(!stands());
}

#[test]
fn a_move_under_way_ends_when_the_tasks_are_taken_back() {
    let record = holding(vec![
        grant("docs.write", Reach::Everything),
        grant("tasks.write", Reach::Everything),
    ]);
    let approved = Approved::default();
    assert!(approved.open(record.clone()));
    let mut without = record.clone();
    without.granted.retain(|one| one.id != "tasks.write");

    approved.renew(without);

    assert!(!approved.stands(&record, Method::DocsMoveEntry));
    assert!(approved.stands(&record, Method::DocsAppend));
}

#[test]
fn a_file_taken_back_ends_the_read_under_way_and_one_approved_meanwhile_does_not() {
    let mut record = holding(vec![grant("linked.read", Reach::Everything)]);
    record.provenance = Provenance::Reviewed;
    record.linked = vec!["~/.one".to_owned()];
    let approved = Approved::default();
    assert!(approved.open(record.clone()));

    let mut more = record.clone();
    more.linked.push("~/.two".to_owned());
    approved.renew(more);
    assert!(approved.stands(&record, Method::LinkedGet));

    let mut none = record.clone();
    none.linked.clear();
    approved.renew(none);
    assert!(!approved.stands(&record, Method::LinkedGet));
}

#[test]
fn what_changed_while_the_plugins_were_read_stands_over_what_was_read_before() {
    let mut record = holding(vec![grant("tasks.read", Reach::Everything)]);
    record.provenance = Provenance::Reviewed;
    let mut gone = record.clone();
    gone.id = "gone-board".to_owned();
    let mut swapped = record.clone();
    swapped.id = "swapped-board".to_owned();
    let approved = Approved::default();
    approved.keep([record.clone(), gone, swapped.clone()]);

    let mut off = record.clone();
    off.granted.clear();
    swapped.print = "another".to_owned();
    let written = [off, swapped];
    approved.catch_up(|kept| written.iter().find(|one| one.id == kept.id).cloned());

    assert!(approved.record(&record.id).unwrap().granted.is_empty());
    for id in ["gone-board", "swapped-board"] {
        assert!(approved.record(id).is_none(), "{id}");
    }
}

fn named(id: &str, provenance: Provenance) -> Installed {
    let mut one = everything();
    one.id = id.to_owned();
    one.provenance = provenance;
    one
}

#[test]
fn closing_the_community_closes_loose_and_listed_and_keeps_the_official_sorted() {
    let approved = Approved::default();
    for one in [
        named("zeta-board", Provenance::Loose),
        named("agents", Provenance::ReviewedToChangeTisty),
        named("alpha-board", Provenance::Listed),
    ] {
        assert!(approved.open(one));
    }
    assert_eq!(
        approved.close_community(),
        vec!["alpha-board".to_owned(), "zeta-board".to_owned()]
    );
    assert!(approved.record("zeta-board").is_none());
    assert!(approved.record("alpha-board").is_none());
    assert!(approved.record("agents").is_some());
    assert!(approved.close_community().is_empty());
}

#[test]
fn a_reserved_id_that_is_not_tistys_own_counts_as_community_when_closing() {
    let approved = Approved::default();
    assert!(approved.open(named("agents", Provenance::Loose)));
    assert!(approved.open(named("brain", Provenance::ReviewedToChangeTisty)));
    assert_eq!(approved.close_community(), vec!["agents".to_owned()]);
    assert!(approved.record("agents").is_none());
    assert!(approved.record("brain").is_some());
}

fn marked_doc(state: &mut State, docs: &Path, kinds: Option<&[&str]>) -> Ulid {
    let id = doc(state, docs, "# Marcado\n", None);
    let marks = kinds.map(|one| one.iter().map(|kind| (*kind).to_owned()).collect());
    state.docs.get_mut(&id).unwrap().kinds = marks;
    id
}

fn listed_ids(state: &State, docs: &Path, record: &Installed) -> Vec<String> {
    ids(&ask(state, docs, record, Method::DocsList, json!({})).unwrap())
}

fn read_by(state: &State, docs: &Path, record: &Installed, id: Ulid) -> Result<Value, Refused> {
    ask(
        state,
        docs,
        record,
        Method::DocsGet,
        json!({"id": seen_file(state, id)}),
    )
}

fn card_of(state: &State, docs: &Path, record: &Installed, id: Ulid) -> Result<Value, Refused> {
    let mut linking = record.clone();
    linking.granted.push(grant("links.read", Reach::Everything));
    ask(
        state,
        docs,
        &linking,
        Method::LinksGetCard,
        json!({"id": seen_file(state, id)}),
    )
}

// What the plugin may reach of a document, by each of the four ways it can ask.
fn reaches(state: &State, docs: &Path, record: &Installed, id: Ulid) -> [bool; 4] {
    let card = card_of(state, docs, record, id);
    [
        listed_ids(state, docs, record).contains(&seen_file(state, id)),
        read_by(state, docs, record, id).is_ok(),
        !matches!(card, Err(Refused::Missing)),
        sight(state, record).shows(&seen_file(state, id)),
    ]
}

#[test]
fn a_type_hidden_from_plugins_leaves_every_listing_read_link_and_sight() {
    let tmp = room();
    let mut state = State::default();
    let plain = marked_doc(&mut state, tmp.path(), Some(&[]));
    let ticket = marked_doc(&mut state, tmp.path(), Some(&["acme/ticket"]));
    told_after_the_cut(&mut state, "acme/ticket", json!({ "plugins": "hidden" }));

    assert_eq!(
        reaches(&state, tmp.path(), &everything(), ticket),
        [false; 4]
    );
    assert_eq!(reaches(&state, tmp.path(), &everything(), plain), [true; 4]);
    assert_eq!(
        listed_ids(&state, tmp.path(), &everything()),
        vec![seen_file(&state, plain)]
    );
}

#[test]
fn a_type_that_names_nothing_of_plugins_is_left_to_what_rules_any_document() {
    let tmp = room();
    let mut state = State::default();
    let ticket = marked_doc(&mut state, tmp.path(), Some(&["acme/ticket"]));
    told_after_the_cut(&mut state, "acme/ticket", json!({ "agents": "closed" }));
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), ticket),
        [true; 4]
    );

    told_after_the_cut(&mut state, "doc", json!({ "plugins": "hidden" }));
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), ticket),
        [false; 4]
    );
}

#[test]
fn a_type_kept_to_its_own_plugin_is_reached_by_that_plugin_alone() {
    let tmp = room();
    let mut state = State::default();
    let theirs = marked_doc(&mut state, tmp.path(), Some(&["kanban-board/ticket"]));
    let another = marked_doc(&mut state, tmp.path(), Some(&["other-plugin/ticket"]));
    let both = marked_doc(
        &mut state,
        tmp.path(),
        Some(&["kanban-board/ticket", "other-plugin/ticket"]),
    );
    for kind in ["kanban-board/ticket", "other-plugin/ticket"] {
        told_after_the_cut(&mut state, kind, json!({ "plugins": "own" }));
    }

    assert_eq!(
        reaches(&state, tmp.path(), &everything(), theirs),
        [true; 4]
    );
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), another),
        [false; 4]
    );
    assert_eq!(reaches(&state, tmp.path(), &everything(), both), [false; 4]);
}

#[test]
fn a_private_type_of_another_plugin_is_read_by_who_was_given_that_type_alone() {
    let tmp = room();
    let mut state = State::default();
    let plain = marked_doc(&mut state, tmp.path(), Some(&[]));
    let theirs = marked_doc(&mut state, tmp.path(), Some(&["other-plugin/ticket"]));
    let both = marked_doc(
        &mut state,
        tmp.path(),
        Some(&["other-plugin/ticket", "third/note"]),
    );
    let unread = marked_doc(&mut state, tmp.path(), None);
    let mine_too = marked_doc(
        &mut state,
        tmp.path(),
        Some(&["kanban-board/card", "other-plugin/ticket"]),
    );
    for kind in ["other-plugin/ticket", "third/note", "kanban-board/card"] {
        told_after_the_cut(&mut state, kind, json!({ "plugins": "own" }));
    }
    let given = reading_type("other-plugin/ticket");

    assert_eq!(reaches(&state, tmp.path(), &given, theirs), [true; 4]);
    assert_eq!(
        reaches(&state, tmp.path(), &given, mine_too),
        [true; 4],
        "its own type keeps nothing from it"
    );
    for closed in [plain, both, unread] {
        assert_eq!(reaches(&state, tmp.path(), &given, closed), [false; 4]);
    }

    told_after_the_cut(
        &mut state,
        "other-plugin/ticket",
        json!({ "plugins": "hidden" }),
    );
    assert_eq!(
        reaches(&state, tmp.path(), &given, theirs),
        [false; 4],
        "the person's policy stands above the permission"
    );
}

#[test]
fn a_type_the_person_opens_to_plugins_is_not_lost_to_who_was_given_it() {
    let tmp = room();
    let mut state = State::default();
    let theirs = marked_doc(&mut state, tmp.path(), Some(&["other-plugin/ticket"]));
    told_after_the_cut(
        &mut state,
        "other-plugin/ticket",
        json!({ "plugins": "visible" }),
    );

    let given = reading_type("other-plugin/ticket");
    assert_eq!(reaches(&state, tmp.path(), &given, theirs), [true; 4]);
}

#[test]
fn reading_the_diary_hands_none_of_it_over() {
    let tmp = room();
    let mut state = State::default();
    let book = diary_book(&mut state, tmp.path(), None);
    let page = doc_with(&mut state, tmp.path(), "month", None, Some(book), None);
    let plain = doc(&mut state, tmp.path(), "plain", None);
    let kept = |state: &State, id: Ulid| {
        kept_from_plugins(tmp.path(), state, "kanban-board", &state.docs[&id])
    };

    assert!(kept(&state, book) && kept(&state, page));
    assert!(!kept(&state, plain));
    told_after_the_cut(&mut state, "diary", json!({ "plugins": "visible" }));
    assert!(
        kept(&state, book) && kept(&state, page),
        "shown to plugins, and still written and shared by none"
    );
}

#[test]
fn a_call_let_in_by_the_private_type_ends_once_that_is_taken_back() {
    let approved = Approved::default();
    let whole = diary_only();
    assert!(approved.open(whole.clone()));
    assert!(approved.stands(&whole, Method::DocsGet));

    let mut without = whole.clone();
    without.granted.clear();
    approved.renew(without);

    assert!(!approved.stands(&whole, Method::DocsGet));
}

#[test]
fn a_document_nobody_read_the_marks_of_is_hidden_when_a_choice_is_more_closed_on_that_axis() {
    let tmp = room();
    let mut state = State::default();
    let unread = marked_doc(&mut state, tmp.path(), None);
    let none = marked_doc(&mut state, tmp.path(), Some(&[]));
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), unread),
        [true; 4]
    );

    told_after_the_cut(&mut state, "acme/ticket", json!({ "plugins": "hidden" }));
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), unread),
        [false; 4]
    );
    assert_eq!(reaches(&state, tmp.path(), &everything(), none), [true; 4]);
}

#[test]
fn a_document_nobody_read_is_hidden_from_another_plugin_when_a_type_is_kept_to_one() {
    let tmp = room();
    let mut state = State::default();
    let unread = marked_doc(&mut state, tmp.path(), None);
    told_after_the_cut(
        &mut state,
        "other-plugin/ticket",
        json!({ "plugins": "own" }),
    );

    assert_eq!(
        reaches(&state, tmp.path(), &everything(), unread),
        [false; 4]
    );
}

#[test]
fn a_page_under_a_hidden_type_s_document_is_hidden_with_it_and_a_visible_one_opens_nothing() {
    let tmp = room();
    let mut state = State::default();
    let ticket = marked_doc(&mut state, tmp.path(), Some(&["acme/ticket"]));
    let page = doc_with(&mut state, tmp.path(), "# Hoja\n", None, Some(ticket), None);
    state.docs.get_mut(&page).unwrap().kinds = Some(Vec::new());
    told_after_the_cut(&mut state, "acme/ticket", json!({ "plugins": "hidden" }));
    told_after_the_cut(&mut state, "acme/open", json!({ "plugins": "visible" }));
    told_after_the_cut(&mut state, "doc", json!({ "plugins": "hidden" }));
    let open = marked_doc(&mut state, tmp.path(), Some(&["acme/open"]));
    let under_open = doc_with(&mut state, tmp.path(), "# Otra\n", None, Some(open), None);
    state.docs.get_mut(&under_open).unwrap().kinds = Some(Vec::new());

    assert_eq!(reaches(&state, tmp.path(), &everything(), page), [false; 4]);
    assert_eq!(reaches(&state, tmp.path(), &everything(), open), [true; 4]);
    assert_eq!(
        reaches(&state, tmp.path(), &everything(), under_open),
        [false; 4],
        "an open parent does not open a common page"
    );
}

#[test]
fn the_settings_are_read_only_with_settings_own_and_only_with_folders_tisty_knows() {
    let mut state = State::default();
    let home = folder(&mut state, None);
    let without = holding(vec![grant("store.own", Reach::Everything)]);
    assert!(matches!(
        plan(&state, &without, Method::SettingsGet, &json!({})),
        Err(Refused::Lacks(_))
    ));
    let with = holding(vec![grant("settings.own", Reach::Everything)]);
    match plan(&state, &with, Method::SettingsGet, &json!({})) {
        Ok(Planned::Settings(record, folders)) => {
            assert_eq!(record.id, with.id);
            assert_eq!(folders, vec![home.to_string()]);
        }
        other => panic!("{other:?}"),
    }
}

fn all_but(method: Option<Method>) -> Installed {
    let ways = method.map(|one| [Some(one.permission()), one.beside()]);
    let granted = tisty_plugin::permission::TABLE
        .iter()
        .filter(|rule| !ways.is_some_and(|ways| ways.contains(&Some(rule.id))))
        .map(|rule| grant(rule.id, Reach::Everything))
        .collect();
    let mut record = holding(granted);
    record.provenance = Provenance::ReviewedToChangeTisty;
    record
}

#[test]
fn each_method_is_denied_without_its_own_permission_whatever_else_was_approved() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let ask =
        |record: &Installed, method| call_until(&session, record, method, &json!({}), &|| false);
    for (name, method) in tisty_plugin::bridge::METHODS {
        // Any linked permission opens it, which its own test holds.
        if !matches!(*method, Method::LinkedAsk | Method::LinkedCheck) {
            let fault = ask(&all_but(Some(*method)), *method).unwrap_err();
            assert_eq!(
                fault.why,
                Refused::Denied,
                "{name} answered without {}",
                method.permission()
            );
            assert!(
                fault.data.is_some(),
                "{name} is refused and does not say what it lacks"
            );
        }
        assert_ne!(
            ask(&all_but(None), *method).map_err(|fault| fault.why),
            Err(Refused::Denied),
            "{name} is denied with {} approved",
            method.permission()
        );
    }
}

#[test]
fn a_permission_the_seal_does_not_allow_admits_no_method() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let mut record = all_but(None);
    record.provenance = Provenance::Loose;
    for (name, method) in tisty_plugin::bridge::METHODS {
        let rule = tisty_plugin::permission::rule_of(method.permission()).unwrap();
        if record.provenance.allows(rule) {
            continue;
        }
        let said = call_until(&session, &record, *method, &json!({}), &|| false);
        assert_eq!(
            said.map_err(|fault| fault.why),
            Err(Refused::Denied),
            "{name}"
        );
    }
}

fn many_tasks(how_many: usize) -> (State, Vec<String>) {
    let mut state = State::default();
    let mut all = Vec::new();
    for at in 0..how_many {
        let id = Ulid::generate();
        let d = tisty_core::event::TaskAdd::new(format!("task {at}"), "a0");
        apply(&mut state, Op::TaskAdd { id, d });
        all.push(id.to_string());
    }
    (state, sorted(all))
}

#[test]
fn a_list_past_the_limit_says_so_and_goes_on_until_each_came_once() {
    let (state, all) = many_tasks(MOST_ITEMS * 2 + 3);
    let mut seen = Vec::new();
    let mut after = Value::Null;
    let mut rounds = 0;
    loop {
        let args = match after.is_null() {
            true => json!({}),
            false => json!({"after": after}),
        };
        let said = ask(
            &state,
            Path::new("."),
            &everything(),
            Method::TasksList,
            args,
        )
        .unwrap();
        rounds += 1;
        seen.extend(ids(&said));
        after = said["next"].clone();
        if after.is_null() {
            break;
        }
        assert_eq!(ids(&said).len(), MOST_ITEMS);
    }
    assert_eq!(rounds, 3);
    assert_eq!(seen, all);
}

#[test]
fn a_list_that_fits_whole_says_nothing_follows() {
    for how_many in [0, 1, MOST_ITEMS] {
        let (state, all) = many_tasks(how_many);
        let said = ask(
            &state,
            Path::new("."),
            &everything(),
            Method::TasksList,
            json!({}),
        )
        .unwrap();
        assert_eq!(ids(&said), all);
        assert_eq!(said["next"], Value::Null, "{how_many}");
    }
}

#[test]
fn a_list_goes_on_from_an_id_that_is_gone_and_refuses_what_is_no_id() {
    let (mut state, all) = many_tasks(3);
    apply(
        &mut state,
        Op::TaskDelete {
            id: all[1].parse().unwrap(),
        },
    );
    let go_on = |method, after: &str| {
        ask(
            &state,
            Path::new("."),
            &everything(),
            method,
            json!({"after": after}),
        )
    };
    assert_eq!(
        ids(&go_on(Method::TasksList, &all[1]).unwrap()),
        all[2..].to_vec()
    );
    for method in [Method::TasksList, Method::DocsList] {
        assert_eq!(go_on(method, "not an id"), Err(Refused::Invalid));
    }
    assert_eq!(
        ask(
            &state,
            Path::new("."),
            &everything(),
            Method::TasksList,
            json!({"after": null}),
        ),
        Err(Refused::Invalid)
    );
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

const EXAMPLE_TASK: &str = "01JH2Z8Q4W3N7RV5KX0M9TCDEF";
const EXAMPLE_LIST: &str = "01JH2ZB7E5T8QH3MWK6XVN4D0R";

fn keys(value: &Value) -> Vec<&str> {
    value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect()
}

fn example_state() -> State {
    let mut state = State::default();
    let list = EXAMPLE_LIST.parse().unwrap();
    let d = ListAdd {
        name: "Home".into(),
        order: "a0".into(),
        color: Some("green".into()),
    };
    apply(&mut state, Op::ListAdd { id: list, d });
    let id = EXAMPLE_TASK.parse().unwrap();
    let mut d = TaskAdd::new("Vaccinate Rina", "a0");
    d.list = Some(list);
    apply(&mut state, Op::TaskAdd { id, d });
    state
}

#[test]
fn every_declared_example_of_tasks_list_and_get_is_answered_in_its_declared_shape() {
    let state = example_state();

    for (args, value) in declared_examples("tasks.list") {
        let said = ask(
            &state,
            Path::new("."),
            &everything(),
            Method::TasksList,
            args.clone(),
        )
        .unwrap();
        assert_eq!(keys(&said), keys(&value), "{args}");
        for card in said["items"].as_array().unwrap() {
            assert_eq!(keys(card), keys(&value["items"][0]), "{args}");
        }
    }
    let get = declared_examples("tasks.get");
    assert!(!get.is_empty());
    for (args, value) in get {
        let said = ask(
            &state,
            Path::new("."),
            &everything(),
            Method::TasksGet,
            args.clone(),
        )
        .unwrap();
        assert_eq!(keys(&said), keys(&value), "{args}");
    }
}

#[test]
fn a_task_and_its_list_are_told_field_by_field() {
    let mut state = example_state();
    let id: TaskId = EXAMPLE_TASK.parse().unwrap();
    let step = Ulid::generate();
    let d = tisty_core::event::StepAdd {
        step,
        text: "Book the visit".into(),
        order: "a0".into(),
    };
    apply(&mut state, Op::StepAdd { id, d });
    let card = json!({
        "id": EXAMPLE_TASK,
        "title": "Vaccinate Rina",
        "closed": false,
        "list": EXAMPLE_LIST,
        "day": null,
        "deadline": null,
        "priority": null,
        "tags": [],
        "partOf": null,
        "closedAt": null,
        "owner": "person",
    });
    let told = |method, args| ask(&state, Path::new("."), &everything(), method, args).unwrap();

    assert_eq!(
        told(Method::TasksList, json!({})),
        json!({"items": [card], "next": null})
    );
    let mut whole = card.clone();
    whole["description"] = Value::Null;
    whole["steps"] = json!([{"id": step.to_string(), "text": "Book the visit", "done": false}]);
    whole["page"] = Value::Null;
    assert_eq!(told(Method::TasksGet, json!({"id": EXAMPLE_TASK})), whole);
    assert_eq!(
        told(Method::TasksListLists, json!({})),
        json!({
            "items": [{"id": EXAMPLE_LIST, "name": "Home", "color": "green", "archived": false}],
            "next": null,
        })
    );
}

#[test]
fn no_read_of_the_tasks_area_takes_an_argument_it_does_not_know() {
    let state = example_state();
    let mut record = everything();
    record
        .granted
        .push(grant("tasks.journal", Reach::Everything));
    record
        .declared
        .push(grant("tasks.journal", Reach::Everything));

    for (method, mut args) in [
        (Method::TasksList, json!({})),
        (Method::TasksGet, json!({"id": EXAMPLE_TASK})),
        (Method::TasksListLists, json!({})),
        (Method::TasksListNotes, json!({"task": EXAMPLE_TASK})),
        (Method::TasksListRecords, json!({"task": EXAMPLE_TASK})),
    ] {
        assert!(
            ask(&state, Path::new("."), &record, method, args.clone()).is_ok(),
            "{method:?}"
        );
        args["colour"] = json!("red");
        assert_eq!(
            plan_until(&state, Path::new(""), &record, method, &args, &|| false).err(),
            Some(Fault::invalid("colour")),
            "{method:?}"
        );
    }
}

#[test]
fn an_added_note_is_answered_with_the_id_that_list_notes_then_gives() {
    let tmp = room();
    let session = opened_session(tmp.path());
    let agent = tisty_core::DeviceId("dev_agent".into());
    let paths = {
        let mut now = session.lock().unwrap();
        now.config.agent_id = Some(agent.clone());
        now.paths.clone()
    };
    let task = Ulid::generate();
    let mut beside = tisty_core::Store::open(paths.store(), agent.clone()).unwrap();
    beside
        .append(Op::DeviceJoin {
            d: agent.clone(),
            k: Some(tisty_core::event::DeviceKind::Agent),
            p: None,
        })
        .unwrap();
    beside
        .append(Op::TaskAdd {
            id: task,
            d: TaskAdd::new("call the vet", "a0"),
        })
        .unwrap();
    let record = holding(vec![
        grant("tasks.read", Reach::Everything),
        grant("tasks.write", Reach::Everything),
        grant("tasks.journal", Reach::Everything),
    ]);
    let call = |method, args: Value| call_until(&session, &record, method, &args, &|| false);

    let written = call(
        Method::TasksAddNote,
        json!({"task": task.to_string(), "text": "The vet opens at nine."}),
    )
    .unwrap();
    let notes = call(Method::TasksListNotes, json!({"task": task.to_string()})).unwrap();

    assert_ne!(written["id"], task.to_string());
    let at = notes["items"][0]["at"].clone();
    assert!(at.is_string());
    assert_eq!(
        notes,
        json!({
            "items": [{
                "id": written["id"],
                "body": {"text": "The vet opens at nine.", "cut": false},
                "replacedBy": null,
                "at": at,
                "by": "plugin",
                "via": "kanban-board",
                "step": null,
            }],
            "next": null,
        })
    );
}

#[test]
fn a_range_without_the_closed_status_names_from_or_to() {
    let state = State::default();
    let day = "2026-12-01";

    for (args, field) in [
        (json!({"from": day}), "from"),
        (json!({"to": day}), "to"),
        (json!({"status": "open", "to": day}), "to"),
    ] {
        assert_eq!(
            plan_until(
                &state,
                Path::new(""),
                &everything(),
                Method::TasksList,
                &args,
                &|| false
            )
            .err(),
            Some(Fault::invalid(field)),
            "{args}"
        );
    }
}

#[test]
fn only_a_yes_that_failed_may_be_given_again() {
    assert_eq!(undone(Refused::Failed), "notWritten");
    for moved in [Refused::Changed, Refused::Missing] {
        assert_eq!(undone(moved), "changed");
    }
    for spent in [
        Refused::Denied,
        Refused::Unapproved,
        Refused::Unfit,
        Refused::TooBig,
        Refused::Lacks(Lacks::system(Ask::Settings)),
    ] {
        assert_eq!(undone(spent), "notDone", "{spent:?}");
    }
}

#[test]
fn a_document_in_reach_whose_words_are_not_here_says_so_and_one_out_of_reach_never_does() {
    let tmp = room();
    let mut state = State::default();
    let here = doc(&mut state, tmp.path(), "# Notes\n", None);
    let shut = doc(&mut state, tmp.path(), "# Shut\n", None);
    apply(&mut state, Op::DocLock { id: shut });
    for one in [here, shut] {
        let file = &state.docs.get(&one).unwrap().file;
        std::fs::remove_file(tmp.path().join(format!("{file}.md"))).unwrap();
    }
    let read = |id: Ulid| {
        let args = json!({ "id": state.docs.get(&id).unwrap().file });
        ask(&state, tmp.path(), &everything(), Method::DocsGet, args).unwrap_err()
    };

    assert_eq!(read(here).code(), "missing");
    assert_eq!(read(shut), Refused::Missing);
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}

#[test]
fn what_does_not_exist_and_what_is_out_of_reach_are_refused_alike() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state);
    let work = list(&mut state);
    let mine = folder(&mut state, None);
    let theirs = folder(&mut state, None);
    let away = task(&mut state, "Work", Some(work));
    let outside = doc(&mut state, tmp.path(), "# Theirs\n", Some(theirs));
    let locked = doc(&mut state, tmp.path(), "# Locked\n", Some(mine));
    apply(&mut state, Op::DocLock { id: locked });
    let record = holding(vec![
        grant("tasks.read", Reach::List(home.to_string())),
        grant("docs.read", Reach::Folder(mine.to_string())),
        grant("links.read", Reach::Everything),
    ]);
    let asked = |method, id: String| ask(&state, tmp.path(), &record, method, json!({ "id": id }));

    for (method, unknown, hidden) in [
        (
            Method::TasksGet,
            Ulid::generate().to_string(),
            vec![away.to_string()],
        ),
        (
            Method::DocsGet,
            "dev_a-99".to_owned(),
            vec![seen_file(&state, outside), seen_file(&state, locked)],
        ),
        (
            Method::LinksGetCard,
            "dev_a-99".to_owned(),
            vec![
                away.to_string(),
                seen_file(&state, outside),
                seen_file(&state, locked),
            ],
        ),
    ] {
        let nothing = asked(method, unknown);
        assert_eq!(nothing, Err(Refused::Missing), "{method:?}");
        for id in hidden {
            assert_eq!(asked(method, id.clone()), nothing, "{method:?} {id}");
        }
    }
}

#[test]
fn a_mark_points_to_a_task_a_document_or_one_idea_of_a_document() {
    let task = Ulid::generate().to_string();
    for (said, kind, id, heading) in [
        (task.clone(), InsteadKind::Task, task.as_str(), None),
        ("dev_a-1".to_owned(), InsteadKind::Doc, "dev_a-1", None),
        (
            "dev_a-1#there".to_owned(),
            InsteadKind::Doc,
            "dev_a-1",
            Some("there"),
        ),
        (
            "dev_a-1#  Spaced out  ".to_owned(),
            InsteadKind::Doc,
            "dev_a-1",
            Some("Spaced out"),
        ),
        (
            format!("{task}#there"),
            InsteadKind::Doc,
            task.as_str(),
            Some("there"),
        ),
    ] {
        let expected = IdeaInstead {
            kind,
            id: id.to_owned(),
            heading: heading.map(str::to_owned),
        };
        assert_eq!(super::pointed(&said), expected, "{said}");
    }
}

#[test]
fn a_private_type_alone_lists_only_the_folders_that_hold_a_document_of_it() {
    let tmp = room();
    let mut state = State::default();
    let above = folder(&mut state, None);
    let holding_one = folder(&mut state, Some(above));
    let common = folder(&mut state, None);
    let ticket = doc(&mut state, tmp.path(), "# Ticket\n", Some(holding_one));
    state.docs.get_mut(&ticket).unwrap().kinds = Some(vec!["other-plugin/ticket".to_owned()]);
    let plain = doc(&mut state, tmp.path(), "# Plain\n", Some(common));
    state.docs.get_mut(&plain).unwrap().kinds = Some(Vec::new());
    told_after_the_cut(
        &mut state,
        "other-plugin/ticket",
        json!({ "plugins": "own" }),
    );

    let said = ask(
        &state,
        tmp.path(),
        &reading_type("other-plugin/ticket"),
        Method::DocsListFolders,
        json!({}),
    )
    .unwrap();

    assert_eq!(ids(&said), vec![holding_one.to_string()]);
    assert_eq!(said["items"][0]["parent"], Value::Null, "{said}");
}
