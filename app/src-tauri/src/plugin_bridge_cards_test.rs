use std::collections::BTreeMap;
use std::path::Path;

use super::*;
use crate::plugin_bridge::{Planned, Refused, answer, plan, search, sight};
use serde_json::{Value, json};
use tisty_core::Op;
use tisty_core::event::{DeviceId, DeviceKind, DocAdd, Event, FolderAdd, ListAdd, Said, TaskAdd};
use tisty_core::model::{Flagged, Priority, Tag, TaskId};
use tisty_plugin::bridge::Method;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

fn at(text: &str) -> jiff::Timestamp {
    text.parse().unwrap()
}

fn apply_at(state: &mut State, who: &str, when: jiff::Timestamp, op: Op) {
    state.apply(&Event::new(DeviceId(who.into()), when, op));
}

fn apply(state: &mut State, op: Op) {
    apply_at(state, "dev_a", at("2026-12-01T00:00:00Z"), op);
}

fn seated() -> State {
    let mut state = State::default();
    let op = Op::DeviceJoin {
        d: DeviceId("dev_robot".into()),
        k: Some(DeviceKind::Agent),
        p: None,
    };
    apply_at(&mut state, "dev_robot", at("2026-12-01T00:00:00Z"), op);
    state
}

fn list(state: &mut State, name: &str, order: &str) -> Ulid {
    let id = Ulid::generate();
    let d = ListAdd {
        name: name.into(),
        order: order.into(),
        color: Some("teal".into()),
    };
    apply(state, Op::ListAdd { id, d });
    id
}

fn task_with(state: &mut State, title: &str, add: impl FnOnce(&mut TaskAdd)) -> TaskId {
    let id = Ulid::generate();
    let mut d = TaskAdd::new(title, "a0");
    add(&mut d);
    apply(state, Op::TaskAdd { id, d });
    id
}

fn task_in(state: &mut State, title: &str, list: Option<Ulid>) -> TaskId {
    task_with(state, title, |d| d.list = list)
}

fn folder(state: &mut State, name: &str, order: &str, parent: Option<Ulid>) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: name.into(),
        order: order.into(),
        parent,
        icon: Some("book".into()),
        color: None,
        computer: None,
    };
    apply(state, Op::FolderAdd { id, d });
    id
}

fn kept(state: &mut State, docs: &Path, body: &str, add: DocAdd) -> Ulid {
    let id = Ulid::generate();
    let file = format!("pc-{}", state.docs.len() + 1);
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
    let add = DocAdd {
        folder,
        ..DocAdd::default()
    };
    kept(state, docs, body, add)
}

fn page(state: &mut State, docs: &Path, body: &str, of: TaskId) -> Ulid {
    let task_of = Some(of);
    let add = DocAdd {
        task_of,
        ..DocAdd::default()
    };
    kept(state, docs, body, add)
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

fn holding(who: &str, granted: Vec<Grant>) -> Installed {
    Installed {
        id: who.to_owned(),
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

fn reader(who: &str) -> Installed {
    holding(
        who,
        vec![
            grant("tasks.read", Reach::Everything),
            grant("docs.read", Reach::Everything),
            grant("links.read", Reach::Everything),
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
) -> Result<Value, Refused> {
    answer(state, docs, record, method, &args)
}

fn get(state: &State, docs: &Path, record: &Installed, id: Ulid) -> Value {
    let args = json!({ "id": id.to_string() });
    ask(state, docs, record, Method::TasksGet, args).unwrap()
}

fn read(state: &State, docs: &Path, record: &Installed, id: &str) -> Result<Value, Refused> {
    ask(state, docs, record, Method::DocsGet, json!({ "id": id }))
}

fn ids_in(cards: &Value) -> Vec<String> {
    let mut out: Vec<String> = cards
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    out.sort();
    out
}

fn items(said: &Value) -> Vec<String> {
    ids_in(&said["items"])
}

fn sorted(all: &[Ulid]) -> Vec<String> {
    let mut out: Vec<String> = all.iter().map(Ulid::to_string).collect();
    out.sort();
    out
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

fn card_day(spec: DateSpec) -> Value {
    let mut state = State::default();
    let id = task_with(&mut state, "T", |d| d.date = Some(spec));
    get(&state, room().path(), &reader("day-card"), id)["day"].clone()
}

#[test]
fn a_day_is_told_as_a_date_and_an_hour_as_a_date_with_it() {
    let all_day = DateSpec::all_day("2026-12-24".parse().unwrap(), "America/Santiago");
    let floating = DateSpec::floating("2026-12-24T09:30:00".parse().unwrap(), "UTC");

    assert_eq!(card_day(all_day), "2026-12-24");
    assert_eq!(card_day(floating), "2026-12-24T09:30");
}

#[test]
fn an_hour_in_a_fixed_zone_is_told_in_this_computers_zone() {
    let tokyo = DateSpec::fixed("2026-12-21T09:30:00".parse().unwrap(), "Asia/Tokyo");
    let here = at("2026-12-21T00:30:00Z").to_zoned_datetime(jiff::tz::TimeZone::system());

    assert_eq!(card_day(tokyo), here.strftime("%Y-%m-%dT%H:%M").to_string());
}

#[test]
fn a_task_card_tells_its_deadline_priority_tags_and_owner() {
    let tmp = room();
    let mut state = seated();
    let bare = task_in(&mut state, "Bare", None);
    let full = task_with(&mut state, "Full", |d| {
        d.deadline = Some(DateSpec::floating(
            "2026-12-31T18:00:00".parse().unwrap(),
            "UTC",
        ));
        d.priority = Some(Priority::Do);
        d.tags = vec![Tag::new("alpha").unwrap(), Tag::new("beta").unwrap()];
    });
    let robot = Ulid::generate();
    let add = TaskAdd::new("By the robot", "a0");
    let op = Op::TaskAdd { id: robot, d: add };
    apply_at(&mut state, "dev_robot", at("2026-12-01T00:00:00Z"), op);
    let record = reader("task-card");

    let bare = get(&state, tmp.path(), &record, bare);
    assert_eq!(bare["priority"], Value::Null);
    assert_eq!(bare["day"], Value::Null);
    assert_eq!(bare["deadline"], Value::Null);
    assert_eq!(bare["tags"], json!([]));
    assert_eq!(bare["closedAt"], Value::Null);
    assert_eq!(bare["owner"], "person");
    let full = get(&state, tmp.path(), &record, full);
    assert_eq!(full["priority"], "do");
    assert_eq!(full["deadline"], "2026-12-31T18:00");
    assert_eq!(full["tags"], json!(["alpha", "beta"]));
    assert_eq!(get(&state, tmp.path(), &record, robot)["owner"], "agent");
}

#[test]
fn part_of_names_a_parent_in_reach_and_is_null_when_it_is_out_of_reach_or_hidden() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state, "Home", "a0");
    let work = list(&mut state, "Work", "b0");
    let near = task_in(&mut state, "Near parent", Some(home));
    let far = task_in(&mut state, "Far parent", Some(work));
    let folded = task_in(&mut state, "Hidden parent", Some(home));
    let mut under = |up: TaskId| {
        task_with(&mut state, "Child", |d| {
            d.part_of = Some(up);
            d.list = Some(home);
        })
    };
    let (a, b, c) = (under(near), under(far), under(folded));
    apply(&mut state, Op::TaskHide { id: folded });
    let only_home = holding(
        "part-of",
        vec![grant("tasks.read", Reach::List(home.to_string()))],
    );

    let told = |id| get(&state, tmp.path(), &only_home, id)["partOf"].clone();
    assert_eq!(told(a), near.to_string());
    assert_eq!(told(b), Value::Null);
    assert_eq!(told(c), Value::Null);
    let all = reader("part-of-all");
    assert_eq!(get(&state, tmp.path(), &all, b)["partOf"], far.to_string());
}

#[test]
fn closed_at_is_told_only_for_a_done_task() {
    let tmp = room();
    let mut state = State::default();
    let open = task_in(&mut state, "Open", None);
    let closing = task_in(&mut state, "Done", None);
    let closed = at("2026-12-10T12:00:00Z");
    let op = Op::TaskDone {
        id: closing,
        filled: false,
    };
    apply_at(&mut state, "dev_a", closed, op);
    let record = reader("closed-at");

    let still_open = get(&state, tmp.path(), &record, open);
    assert_eq!(still_open["closedAt"], Value::Null);
    assert_eq!(still_open["closed"], false);
    let said = get(&state, tmp.path(), &record, closing);
    assert_eq!(said["closedAt"], closed.to_string());
    assert_eq!(said["closed"], true);
}

fn done(state: &mut State, title: &str, when: &str, due: Option<&str>, filled: bool) -> TaskId {
    let id = task_with(state, title, |d| {
        d.date = due.map(|day| DateSpec::all_day(day.parse().unwrap(), "UTC"));
    });
    apply_at(state, "dev_a", at(when), Op::TaskDone { id, filled });
    id
}

fn day_here(when: &str) -> String {
    at(when)
        .to_zoned_datetime(jiff::tz::TimeZone::system())
        .date()
        .to_string()
}

#[test]
fn tasks_list_brings_the_open_ones_unless_asked_for_the_closed_and_never_a_dropped_or_hidden_one() {
    let tmp = room();
    let mut state = State::default();
    let open = task_in(&mut state, "Open", None);
    let first = done(&mut state, "A", "2026-12-10T12:00:00Z", None, false);
    let dropped = task_in(&mut state, "Dropped", None);
    apply(&mut state, Op::TaskDrop { id: dropped });
    let folded = done(&mut state, "Folded", "2026-12-10T12:00:00Z", None, false);
    apply(&mut state, Op::TaskHide { id: folded });
    let record = reader("list-status");
    let list = |args: Value| ask(&state, tmp.path(), &record, Method::TasksList, args).unwrap();

    assert_eq!(items(&list(json!({}))), [open.to_string()]);
    assert_eq!(items(&list(json!({"status": "open"}))), [open.to_string()]);
    let closed = list(json!({"status": "closed"}));
    assert_eq!(items(&closed), [first.to_string()]);
    assert_eq!(closed["items"][0]["closed"], true);
}

#[test]
fn from_and_to_count_both_days_in_by_the_day_tisty_counts_the_closing_on() {
    let tmp = room();
    let mut state = State::default();
    let a = done(&mut state, "A", "2026-12-10T12:00:00Z", None, false);
    let b = done(&mut state, "B", "2026-12-12T12:00:00Z", None, false);
    let filled = done(
        &mut state,
        "Filled",
        "2026-12-14T12:00:00Z",
        Some("2026-12-01"),
        true,
    );
    let record = reader("list-days");
    let day_a = day_here("2026-12-10T12:00:00Z");
    let day_b = day_here("2026-12-12T12:00:00Z");
    let between = |from: Option<&str>, to: Option<&str>| {
        let mut args = json!({"status": "closed"});
        if let Some(from) = from {
            args["from"] = json!(from);
        }
        if let Some(to) = to {
            args["to"] = json!(to);
        }
        items(&ask(&state, tmp.path(), &record, Method::TasksList, args).unwrap())
    };
    let (day_a, day_b) = (day_a.as_str(), day_b.as_str());

    assert_eq!(between(None, None), sorted(&[a, b, filled]));
    assert_eq!(between(Some(day_a), Some(day_a)), [a.to_string()]);
    assert_eq!(between(Some(day_a), Some(day_b)), sorted(&[a, b]));
    assert_eq!(between(Some(day_b), None), [b.to_string()]);
    assert_eq!(between(None, Some(day_a)), sorted(&[a, filled]));
    assert_eq!(
        between(Some("2026-12-01"), Some("2026-12-01")),
        [filled.to_string()]
    );
    assert!(between(Some("2026-12-02"), Some("2026-12-09")).is_empty());
}

#[test]
fn a_range_on_open_tasks_and_a_bad_status_or_day_are_invalid() {
    let tmp = room();
    let state = State::default();
    let record = reader("list-invalid");

    for args in [
        json!({"from": "2026-12-01"}),
        json!({"to": "2026-12-01"}),
        json!({"status": "open", "from": "2026-12-01"}),
        json!({"status": "all"}),
        json!({"status": 1}),
        json!({"status": "closed", "from": "tomorrow"}),
        json!({"status": "closed", "to": "2026-13-40"}),
        json!({"status": "closed", "from": 20261201}),
    ] {
        assert_eq!(
            ask(&state, tmp.path(), &record, Method::TasksList, args.clone()),
            Err(Refused::Invalid),
            "{args}"
        );
    }
}

#[test]
fn the_closed_tasks_are_paged_with_next_and_after() {
    let tmp = room();
    let mut state = State::default();
    let mut every = Vec::new();
    for n in 0..501 {
        let id = task_in(&mut state, &format!("T{n}"), None);
        apply(&mut state, Op::TaskDone { id, filled: false });
        every.push(id);
    }
    let record = reader("list-pages");
    let closed = |after: Option<&str>| {
        let mut args = json!({"status": "closed"});
        if let Some(after) = after {
            args["after"] = json!(after);
        }
        ask(&state, tmp.path(), &record, Method::TasksList, args).unwrap()
    };

    let first = closed(None);
    assert_eq!(first["items"].as_array().unwrap().len(), 500);
    let next = first["next"].as_str().unwrap().to_owned();
    let second = closed(Some(&next));
    assert_eq!(second["items"].as_array().unwrap().len(), 1);
    assert_eq!(second["next"], Value::Null);
    let mut both = items(&first);
    both.extend(items(&second));
    both.sort();
    assert_eq!(both, sorted(&every));
}

fn whole(said: Result<Value, Refused>) -> Value {
    let said = said.unwrap();
    assert_eq!(said["next"], Value::Null);
    said["items"].clone()
}

#[test]
fn lists_come_ordered_and_only_those_within_reach_and_a_name_outside_it_is_never_said() {
    let tmp = room();
    let mut state = State::default();
    let late = list(&mut state, "Late", "b0");
    let early = list(&mut state, "Early", "a0");
    let secret = list(&mut state, "Secretname", "c0");
    let old = list(&mut state, "Old", "d0");
    apply(&mut state, Op::ListArchive { id: old });
    let narrow = holding(
        "lists-narrow",
        vec![grant("tasks.read", Reach::List(early.to_string()))],
    );
    let lists = |record: &Installed| {
        whole(ask(
            &state,
            tmp.path(),
            record,
            Method::TasksListLists,
            json!({}),
        ))
    };

    let all = lists(&reader("lists-all"));
    let said: Vec<String> = all
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(said, [early, late, secret, old].map(|id| id.to_string()));
    assert_eq!(all[0]["name"], "Early");
    assert_eq!(all[0]["color"], "teal");
    assert_eq!(all[0]["archived"], false);
    assert_eq!(all[3]["archived"], true);

    let some = lists(&narrow);
    assert_eq!(ids_in(&some), [early.to_string()]);
    let text = some.to_string();
    for name in ["Late", "Secretname", "Old"] {
        assert!(!text.contains(name), "{name}");
    }
}

#[test]
fn folders_come_ordered_with_a_parent_only_in_reach_and_an_archived_one_only_when_unlocked() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, "Top", "b0", None);
    let child = folder(&mut state, "Child", "a0", Some(top));
    let other = folder(&mut state, "Secretname", "c0", None);
    let old = folder(&mut state, "Old", "d0", None);
    apply(&mut state, Op::FolderArchive { id: old });
    let folders = |record: &Installed| {
        whole(ask(
            &state,
            tmp.path(),
            record,
            Method::DocsListFolders,
            json!({}),
        ))
    };

    let seen = folders(&reader("folders-all"));
    let said: Vec<String> = seen
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(said, [child, top, other].map(|id| id.to_string()));
    assert_eq!(seen[0]["parent"], top.to_string());
    assert_eq!(seen[1]["parent"], Value::Null);
    assert_eq!(seen[0]["icon"], "book");
    assert_eq!(seen[0]["name"], "Child");

    let with_old = folders(&unlocked("folders-unlocked"));
    assert!(ids_in(&with_old).contains(&old.to_string()));

    let kept_to_child = holding(
        "folders-child",
        vec![grant("docs.read", Reach::Folder(child.to_string()))],
    );
    let narrow = folders(&kept_to_child);
    assert_eq!(ids_in(&narrow), [child.to_string()]);
    assert_eq!(narrow[0]["parent"], Value::Null);
    let text = narrow.to_string();
    for name in ["Top", "Secretname", "Old"] {
        assert!(!text.contains(name), "{name}");
    }
}

#[test]
fn a_plugin_kept_to_the_agents_folder_is_told_that_one_and_those_below_it() {
    let tmp = room();
    let mut state = State::default();
    let agents = Ulid::generate();
    let d = FolderAdd {
        name: "AGENTS".into(),
        order: "a0".into(),
        parent: None,
        icon: Some("robot".into()),
        color: None,
        computer: None,
    };
    apply(&mut state, Op::FolderAdd { id: agents, d });
    let below = folder(&mut state, "Rules", "b0", Some(agents));
    folder(&mut state, "Secretname", "c0", None);
    let record = holding(
        "folders-agents",
        vec![grant("docs.read", Reach::Root(Root::Agents))],
    );

    let seen = whole(ask(
        &state,
        tmp.path(),
        &record,
        Method::DocsListFolders,
        json!({}),
    ));

    assert_eq!(ids_in(&seen), sorted(&[agents, below]));
    assert_eq!(seen[1]["parent"], agents.to_string());
}

#[test]
fn a_doc_card_is_named_by_its_file_and_tells_tags_language_dates_and_marks() {
    let tmp = room();
    let mut state = State::default();
    let made = at("2026-11-01T08:00:00Z");
    let wrote = at("2026-11-02T09:00:00Z");
    let add = DocAdd {
        made: Some(made),
        wrote: Some(wrote),
        ..DocAdd::default()
    };
    let plain = kept(&mut state, tmp.path(), "# Plain\n", add);
    let bare = doc(&mut state, tmp.path(), "# Bare\n");
    let shut = doc(&mut state, tmp.path(), "# Shut\n");
    let old = doc(&mut state, tmp.path(), "# Old\n");
    apply(&mut state, Op::DocLock { id: shut });
    apply(&mut state, Op::DocArchive { id: old });
    let one = state.docs.get_mut(&plain).unwrap();
    one.tags = vec![Tag::new("alpha").unwrap()];
    one.lang = Some("es".into());
    one.flagged = Some(Flagged {
        at: made,
        by: DeviceId("dev_a".into()),
        body: "check".into(),
        via: None,
        reason: None,
        instead: None,
    });
    let record = unlocked("doc-card");
    let card = |id: Ulid| read(&state, tmp.path(), &record, &file_of(&state, id)).unwrap();

    let said = card(plain);
    assert_eq!(said["id"], file_of(&state, plain));
    assert!(said.get("file").is_none());
    assert_eq!(said["kind"], "doc");
    assert_eq!(said["tags"], json!(["alpha"]));
    assert_eq!(said["language"], "es");
    assert_eq!(said["createdAt"], made.to_string());
    assert_eq!(said["changedAt"], wrote.to_string());
    assert_eq!(said["flagged"], true);
    assert_eq!(said["locked"], false);
    assert_eq!(said["archived"], false);
    let said = card(bare);
    assert_eq!(said["language"], Value::Null);
    assert_eq!(said["tags"], json!([]));
    assert_eq!(said["flagged"], false);
    assert_eq!(card(shut)["locked"], true);
    assert_eq!(card(old)["archived"], true);
}

#[test]
fn a_doc_kind_is_the_diary_ideas_the_plugins_own_type_or_plain_doc() {
    let tmp = room();
    let mut state = State::default();
    let said = Some(Said {
        diary: true,
        kinds: None,
        ..Said::default()
    });
    let add = DocAdd {
        said,
        ..DocAdd::default()
    };
    let diary = kept(&mut state, tmp.path(), "# Diary\n", add);
    let ideas = doc(&mut state, tmp.path(), "# Ideas\n");
    state.docs.get_mut(&ideas).unwrap().brainstorm = true;
    let own = doc(&mut state, tmp.path(), "# Own\n");
    state.docs.get_mut(&own).unwrap().kinds = Some(vec!["kanban-board/board".into()]);
    let theirs = doc(&mut state, tmp.path(), "# Theirs\n");
    state.docs.get_mut(&theirs).unwrap().kinds = Some(vec!["other-plugin/board".into()]);
    let broad = holding("kanban-board", vec![grant("docs.read", Reach::Everything)]);
    let diarist = Installed {
        provenance: Provenance::Listed,
        ..holding(
            "kanban-board",
            vec![grant("docs.private", Reach::Type("diary".to_owned()))],
        )
    };
    let kind = |record: &Installed, id: Ulid| {
        let said = read(&state, tmp.path(), record, &file_of(&state, id));
        said.map(|said| said["kind"].clone())
    };

    assert_eq!(kind(&diarist, diary), Ok(json!("diary")));
    assert_eq!(kind(&broad, ideas), Ok(json!("ideas")));
    assert_eq!(kind(&broad, own), Ok(json!("kanban-board/board")));
    assert_eq!(kind(&broad, theirs), Ok(json!("doc")));
}

#[test]
fn no_card_of_a_document_carries_a_device_id() {
    let tmp = room();
    let mut state = State::default();
    let add = DocAdd {
        made: Some(at("2026-11-01T08:00:00Z")),
        wrote: Some(at("2026-11-02T09:00:00Z")),
        by: Some("dev_a".into()),
        ..DocAdd::default()
    };
    let id = kept(&mut state, tmp.path(), "# Plain\n", add);
    let fold = folder(&mut state, "F", "a0", None);
    doc_in(&mut state, tmp.path(), "# In\n", fold);
    let record = unlocked("no-device");

    let one = read(&state, tmp.path(), &record, &file_of(&state, id)).unwrap();
    let listed = ask(&state, tmp.path(), &record, Method::DocsList, json!({})).unwrap();
    let folders = whole(ask(
        &state,
        tmp.path(),
        &record,
        Method::DocsListFolders,
        json!({}),
    ));
    for said in [one, listed, folders] {
        assert!(!said.to_string().contains("dev_"), "{said}");
    }
}

#[test]
fn docs_read_takes_the_public_name_of_a_document_and_a_ulid_is_denied() {
    let tmp = room();
    let mut state = State::default();
    let id = doc(&mut state, tmp.path(), "# Same\n\nwords\n");
    let record = reader("read-both");

    let by_file = read(&state, tmp.path(), &record, &file_of(&state, id)).unwrap();
    let by_id = read(&state, tmp.path(), &record, &id.to_string());

    assert_eq!(by_file["id"], file_of(&state, id));
    assert_eq!(by_file["body"]["text"], "# Same\n\nwords\n");
    assert_eq!(by_id, Err(Refused::Missing));
}

#[test]
fn a_file_out_of_reach_and_one_that_is_unknown_are_refused_alike() {
    let tmp = room();
    let mut state = State::default();
    let top = folder(&mut state, "Top", "a0", None);
    let other = folder(&mut state, "Other", "b0", None);
    let away = doc_in(&mut state, tmp.path(), "# Away\n", other);
    let only_top = holding(
        "read-denied",
        vec![grant("docs.read", Reach::Folder(top.to_string()))],
    );

    let away_file = read(&state, tmp.path(), &only_top, &file_of(&state, away));
    let away_id = read(&state, tmp.path(), &only_top, &away.to_string());
    let unknown = read(&state, tmp.path(), &only_top, "pc-99");

    assert_eq!(away_file, Err(Refused::Missing));
    assert_eq!(away_id, Err(Refused::Missing));
    assert_eq!(unknown, away_file);
}

#[test]
fn a_long_body_is_walked_with_from_and_next_back_to_exactly_the_whole_text() {
    let tmp = room();
    let mut state = State::default();
    let whole: String = "aé日😀b".chars().cycle().take(220_001).collect();
    let id = doc(&mut state, tmp.path(), &whole);
    let record = reader("read-walk");

    let mut told = String::new();
    let file = file_of(&state, id);
    let mut after = None;
    let mut steps = 0;
    loop {
        let mut args = json!({"id": file});
        if let Some(after) = &after {
            args["after"] = json!(after);
        }
        let said = ask(&state, tmp.path(), &record, Method::DocsGet, args).unwrap();
        let text = said["body"]["text"].as_str().unwrap();
        assert!(text.chars().count() <= 200_000);
        told.push_str(text);
        steps += 1;
        match said["next"].as_str() {
            Some(next) => {
                assert_eq!(said["body"]["cut"], true);
                after = Some(next.to_owned());
            }
            None => {
                assert_eq!(said["body"]["cut"], false);
                break;
            }
        }
    }
    assert_eq!(steps, 2);
    assert_eq!(told, whole);
    let first = read(&state, tmp.path(), &record, &file).unwrap();
    assert_eq!(first["next"], "200000");
}

#[test]
fn after_the_end_gives_no_text_and_no_next_and_a_bad_after_is_invalid() {
    let tmp = room();
    let mut state = State::default();
    let id = doc(&mut state, tmp.path(), "short");
    let record = reader("read-past");
    let read_after = |after: Value| {
        let args = json!({"id": file_of(&state, id), "after": after});
        ask(&state, tmp.path(), &record, Method::DocsGet, args)
    };

    for after in [json!("5"), json!("6"), json!("1000000")] {
        let said = read_after(after).unwrap();
        assert_eq!(said["body"]["text"], "");
        assert_eq!(said["body"]["cut"], false);
        assert_eq!(said["next"], Value::Null);
    }
    assert_eq!(read_after(json!("2")).unwrap()["body"]["text"], "ort");
    for after in [
        Value::Null,
        json!(2),
        json!("-1"),
        json!("x"),
        json!(true),
        json!(["1"]),
    ] {
        let said = read_after(after.clone());
        assert_eq!(said, Err(Refused::Invalid), "{after}");
    }
}

struct Page {
    told: bool,
    shown: bool,
    found: bool,
}

fn page_in(state: &State, docs: &Path, record: &Installed, task: TaskId, file: &str) -> Page {
    let said = get(state, docs, record, task);
    let args = json!({"query": "zephyr"});
    let asked = search::asked(state, record, Method::TasksSearch, &args, &|| false).unwrap();
    let results = search::found(&asked, docs, &|| false).unwrap();
    Page {
        told: !said["page"].is_null(),
        shown: sight(state, record).shows(file),
        found: results["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|one| one["id"] == task.to_string()),
    }
}

fn pages() -> (State, tempfile::TempDir, TaskId, Ulid) {
    let tmp = room();
    let mut state = State::default();
    let id = task_in(&mut state, "Moving", None);
    let page = page(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n", id);
    (state, tmp, id, page)
}

#[test]
fn a_tasks_page_is_told_shown_and_searched_when_docs_read_reaches_the_whole_store() {
    let (state, tmp, id, page) = pages();
    let file = file_of(&state, page);
    let record = reader("page-whole");

    let said = page_in(&state, tmp.path(), &record, id, &file);

    assert!(said.told && said.shown && said.found);
    let told = get(&state, tmp.path(), &record, id);
    assert_eq!(told["page"]["text"], "# Notes\n\nthe zephyr line\n");
}

#[test]
fn the_page_of_a_closed_task_is_told_shown_and_searched_without_docs_locked() {
    let (mut state, tmp, id, page) = pages();
    let file = file_of(&state, page);
    apply(&mut state, Op::TaskDone { id, filled: false });
    assert!(state.held_away(&state.docs[&page]));

    let said = page_in(&state, tmp.path(), &reader("page-closed"), id, &file);

    assert!(said.told && said.shown && said.found);
}

#[test]
fn a_tasks_page_is_out_without_docs_read_and_under_a_folder_grant() {
    let (mut state, tmp, id, page) = pages();
    let file = file_of(&state, page);
    let top = folder(&mut state, "Top", "a0", None);
    let without = holding("page-no-docs", vec![grant("tasks.read", Reach::Everything)]);
    let in_folder = holding(
        "page-folder",
        vec![
            grant("tasks.read", Reach::Everything),
            grant("docs.read", Reach::Folder(top.to_string())),
        ],
    );

    for record in [without, in_folder] {
        let said = page_in(&state, tmp.path(), &record, id, &file);
        assert!(!said.told && !said.shown && !said.found, "{}", record.id);
    }
}

#[test]
fn a_locked_page_needs_docs_locked() {
    let (mut state, tmp, id, page) = pages();
    let file = file_of(&state, page);
    apply(&mut state, Op::DocLock { id: page });

    let without = page_in(&state, tmp.path(), &reader("page-locked"), id, &file);
    let with = page_in(&state, tmp.path(), &unlocked("page-unlocked"), id, &file);

    assert!(!without.told && !without.shown && !without.found);
    assert!(with.told && with.shown && with.found);
}

#[test]
fn a_page_the_person_hides_from_plugins_is_not_told_shown_or_searched() {
    let (mut state, tmp, id, page) = pages();
    let file = file_of(&state, page);

    let before = page_in(&state, tmp.path(), &reader("page-policy"), id, &file);
    hidden_from_plugins(&mut state, "doc");
    let after = page_in(&state, tmp.path(), &reader("page-policy-after"), id, &file);

    assert!(before.told && before.shown && before.found);
    assert!(!after.told && !after.shown && !after.found);
}

#[test]
fn a_page_of_a_task_out_of_reach_is_not_shown_and_the_task_is_denied() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state, "Home", "a0");
    let work = list(&mut state, "Work", "b0");
    let away = task_in(&mut state, "Away", Some(work));
    let page = page(&mut state, tmp.path(), "# Notes\n\nthe zephyr line\n", away);
    let file = file_of(&state, page);
    let only_home = holding(
        "page-other-list",
        vec![
            grant("tasks.read", Reach::List(home.to_string())),
            grant("docs.read", Reach::Everything),
        ],
    );

    assert!(!sight(&state, &only_home).shows(&file));
    let args = json!({"id": away.to_string()});
    let said = ask(&state, tmp.path(), &only_home, Method::TasksGet, args);
    assert_eq!(said, Err(Refused::Missing));
}

fn card_of(state: &State, record: &Installed, id: &str) -> Result<(), Refused> {
    let said = plan(state, record, Method::LinksGetCard, &json!({ "id": id }))?;
    assert!(matches!(said, Planned::Card(..)));
    Ok(())
}

#[test]
fn a_tag_worn_by_something_reached_is_not_refused_and_one_out_of_reach_or_unknown_is_denied() {
    let tmp = room();
    let mut state = State::default();
    let home = list(&mut state, "Home", "a0");
    let work = list(&mut state, "Work", "b0");
    task_with(&mut state, "Near", |d| {
        d.list = Some(home);
        d.tags = vec![Tag::new("near").unwrap(), Tag::new("both").unwrap()];
    });
    task_with(&mut state, "Far", |d| {
        d.list = Some(work);
        d.tags = vec![Tag::new("far").unwrap(), Tag::new("both").unwrap()];
    });
    let hidden = task_with(&mut state, "Hidden", |d| {
        d.list = Some(home);
        d.tags = vec![Tag::new("folded").unwrap()];
    });
    apply(&mut state, Op::TaskHide { id: hidden });
    let tagged = doc(&mut state, tmp.path(), "# Tagged\n");
    state.docs.get_mut(&tagged).unwrap().tags = vec![Tag::new("onadoc").unwrap()];
    let shut = doc(&mut state, tmp.path(), "# Shut\n");
    state.docs.get_mut(&shut).unwrap().tags = vec![Tag::new("onshut").unwrap()];
    apply(&mut state, Op::DocLock { id: shut });
    let only_home = holding(
        "tag-card",
        vec![
            grant("tasks.read", Reach::List(home.to_string())),
            grant("docs.read", Reach::Everything),
            grant("links.read", Reach::Everything),
        ],
    );

    for tag in ["#near", "#both", "#onadoc"] {
        assert_eq!(card_of(&state, &only_home, tag), Ok(()), "{tag}");
    }
    for tag in ["#far", "#folded", "#onshut", "#nothingwearsit"] {
        let said = card_of(&state, &only_home, tag);
        assert_eq!(said, Err(Refused::Missing), "{tag}");
    }
    let with_locked = unlocked("tag-card-unlocked");
    assert_eq!(card_of(&state, &with_locked, "#onshut"), Ok(()));
}

#[test]
fn a_tag_worn_only_by_a_page_the_plugin_may_not_read_is_denied() {
    let tmp = room();
    let mut state = State::default();
    let id = task_in(&mut state, "Moving", None);
    let page = page(&mut state, tmp.path(), "# Notes\n", id);
    state.docs.get_mut(&page).unwrap().tags = vec![Tag::new("onapage").unwrap()];
    let tasks_only = holding(
        "tag-page",
        vec![
            grant("tasks.read", Reach::Everything),
            grant("links.read", Reach::Everything),
        ],
    );

    let said = card_of(&state, &tasks_only, "#onapage");
    assert_eq!(said, Err(Refused::Missing));
    assert_eq!(
        card_of(&state, &reader("tag-page-docs"), "#onapage"),
        Ok(())
    );
}
