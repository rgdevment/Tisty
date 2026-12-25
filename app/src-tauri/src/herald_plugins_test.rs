use std::sync::Mutex;

use serde_json::json;
use tisty_core::event::{DocAdd, Event, Filed, FolderAdd, SCHEMA_VERSION, TaskAdd, TaskPatch};
use tisty_core::{DateSpec, DeviceId, Op, Paths, Store, TaskId};
use tisty_plugin::bridge::Method;
use tisty_plugin::calls::changes::Became;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::{Grant, Installed};
use tisty_plugin::trust::Provenance;
use ulid::Ulid;

use super::*;
use crate::Session;
use crate::plugin_bridge::{Approved, Fault, call_until};
use crate::plugin_events::{Hearing, news};
use crate::to_window::Saved;

struct Desk {
    paths: Paths,
    session: Mutex<Session>,
    watching: Watching,
    waiting: Waiting,
    hearing: Hearing,
    approved: Approved,
    record: Installed,
    task: TaskId,
    _tmp: tempfile::TempDir,
}

fn grant(id: &str, reach: Reach) -> Grant {
    Grant {
        id: id.to_owned(),
        required: false,
        reach,
        within: None,
    }
}

fn listener() -> Installed {
    let granted = vec![
        grant("tasks.read", Reach::Everything),
        grant("docs.read", Reach::Everything),
        grant("events.hear", Reach::Event("tasks".to_owned())),
        grant("events.hear", Reach::Event("docs".to_owned())),
    ];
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
        guides: Default::default(),
        linked: Vec::new(),
        stated: tisty_plugin::runs::Stated::default(),
    }
}

// Another program with the same store, as an agent's server is.
fn beside(paths: &Paths, op: Op) {
    let who = DeviceId("dev_someone_else".into());
    Store::open(paths.store(), who).unwrap().append(op).unwrap();
}

fn added(title: &str) -> (TaskId, Op) {
    let id = Ulid::generate();
    let d = TaskAdd::new(title, "a0");
    (id, Op::TaskAdd { id, d })
}

fn paper(paths: &Paths, folder: Option<Ulid>) -> (Ulid, String) {
    let who = DeviceId("dev_someone_else".into());
    let made = tisty_core::docs::create(&paths.docs(), &who, "# Minutes\n").unwrap();
    let d = DocAdd {
        file: made.id.clone(),
        order: made.id.clone(),
        folder,
        ..Default::default()
    };
    let id = Ulid::generate();
    beside(paths, Op::DocAdd { id, d });
    (id, made.id)
}

fn folder(paths: &Paths, name: &str) -> Ulid {
    let id = Ulid::generate();
    let d = FolderAdd {
        name: name.to_owned(),
        order: "a0".to_owned(),
        parent: None,
        icon: None,
        color: None,
        computer: None,
    };
    beside(paths, Op::FolderAdd { id, d });
    id
}

fn renamed(id: TaskId, title: &str) -> Op {
    let d = TaskPatch {
        title: Some(title.to_owned()),
        ..Default::default()
    };
    Op::TaskUpdate { id, d }
}

fn look(watching: &mut Watching, paths: &Paths) {
    let now = jiff::Timestamp::now();
    watching.owed(paths, now, now);
}

// A line only a newer Tisty may read stops every reading of the store.
fn unreadable(paths: &Paths) -> std::path::PathBuf {
    let newer = paths.store().join("dev_newer");
    std::fs::create_dir_all(&newer).unwrap();
    let mut line = json!(Event::new(
        DeviceId("dev_newer".into()),
        jiff::Timestamp::now(),
        added("From a newer Tisty").1
    ));
    line["v"] = json!(SCHEMA_VERSION + 1);
    std::fs::write(newer.join("active.tisty"), format!("{line}\n")).unwrap();
    newer
}

fn desk() -> Desk {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    let (task, op) = added("Buy milk");
    beside(&paths, op);
    tisty_core::docs::write(&paths.docs(), "dev0-0001", "# Notes\n").unwrap();
    let session = Session::at(paths.clone()).unwrap();
    let mut watching = Watching::default();
    look(&mut watching, &paths);
    let (hearing, approved, record) = (Hearing::default(), Approved::default(), listener());
    hearing.set(&["tasks".to_owned(), "docs".to_owned()]);
    assert!(approved.open(record.clone()));
    Desk {
        paths,
        session: Mutex::new(session),
        watching,
        waiting: Waiting::default(),
        hearing,
        approved,
        record,
        task,
        _tmp: tmp,
    }
}

impl Desk {
    // One round of the watch: whether the window is stirred, and then what the plugins are told.
    fn round(&mut self) -> (bool, Option<Saved>) {
        self.waiting.begins(self.hearing.any(), &mut self.watching);
        let now = jiff::Timestamp::now();
        let (_, _, stirred) = self.watching.owed(&self.paths, now, now);
        let mut told = None;
        self.waiting
            .ends(&mut self.watching, |written, stood, states| {
                let plugins = (&self.hearing, &self.approved);
                match news(&self.session, plugins, written, stood, states) {
                    Ok(said) => {
                        told = said;
                        true
                    }
                    Err(_) => false,
                }
            });
        (stirred, told)
    }

    fn told(&mut self) -> Option<Saved> {
        self.round().1
    }

    fn changes(&self, saved: &Saved) -> Vec<(String, Became)> {
        let told = &saved.tasks[&self.record.id];
        told.items
            .iter()
            .map(|one| (one.id.clone(), one.change))
            .collect()
    }

    fn read(&self, method: Method, id: &str) -> Result<serde_json::Value, Fault> {
        let args = json!({ "id": id });
        call_until(&self.session, &self.record, method, &args, &|| false)
    }

    fn title(&self) -> String {
        let said = self.read(Method::TasksGet, &self.task.to_string()).unwrap();
        said["title"].as_str().unwrap().to_owned()
    }

    fn stale(&self) -> bool {
        self.session.lock().unwrap().stale()
    }
}

#[test]
fn a_plugin_that_hears_of_a_task_renamed_beside_the_window_reads_its_new_title() {
    let mut desk = desk();
    beside(&desk.paths, renamed(desk.task, "Buy bread"));

    let saved = desk.told().unwrap();
    assert_eq!(
        desk.changes(&saved),
        [(desk.task.to_string(), Became::Changed)]
    );
    assert_eq!(desk.title(), "Buy bread");
}

#[test]
fn a_plugin_that_hears_of_a_task_and_a_document_just_made_beside_the_window_may_read_both() {
    let mut desk = desk();
    let (task, op) = added("Call Ana");
    beside(&desk.paths, op);
    let (_, file) = paper(&desk.paths, None);

    let saved = desk.told().unwrap();
    assert_eq!(saved.kinds, ["tasks", "docs"]);
    assert_eq!(saved.docs, [desk.record.id.clone()]);
    assert_eq!(desk.changes(&saved), [(task.to_string(), Became::Created)]);
    let task = desk.read(Method::TasksGet, &task.to_string());
    let doc = desk.read(Method::DocsGet, &file);
    assert_eq!((task.is_ok(), doc.is_ok()), (true, true));
    assert_eq!(task.unwrap()["title"], "Call Ana");
    let doc = doc.unwrap().to_string();
    assert!(doc.contains("# Minutes"), "{doc}");
}

#[test]
fn a_reading_the_window_began_before_a_plugin_heard_never_takes_the_change_from_it() {
    let mut desk = desk();
    let writes = desk.session.lock().unwrap().writes();
    let older = crate::session::projected(&desk.paths, writes).unwrap();
    beside(&desk.paths, renamed(desk.task, "Buy bread"));
    assert!(desk.told().is_some());

    desk.session.lock().unwrap().adopt(older);
    assert_eq!(desk.title(), "Buy bread");
}

#[test]
fn a_session_left_behind_with_a_store_nobody_can_read_still_answers_with_what_it_holds() {
    let mut desk = desk();
    beside(&desk.paths, renamed(desk.task, "Buy bread"));
    assert!(desk.told().is_some());

    unreadable(&desk.paths);
    desk.session.lock().unwrap().fell_behind();
    assert_eq!(desk.title(), "Buy bread");
}

#[test]
fn a_change_no_plugin_hears_has_nothing_read_again_for_them() {
    let mut desk = desk();
    desk.hearing.set(&["docs".to_owned()]);
    beside(&desk.paths, renamed(desk.task, "Buy bread"));

    assert_eq!(desk.told(), None);
    assert!(desk.stale());
    assert_eq!(desk.title(), "Buy milk");
    assert!(desk.stale(), "a read alone does not read the store again");
}

#[test]
fn a_store_nobody_can_read_for_a_while_holds_the_change_and_tells_it_once() {
    let mut desk = desk();
    assert_eq!(desk.told(), None);
    beside(&desk.paths, renamed(desk.task, "Buy bread"));
    let newer = unreadable(&desk.paths);
    for n in 0..3 {
        let doc = format!("dev0-000{}", n + 2);
        tisty_core::docs::write(&desk.paths.docs(), &doc, "# Minutes\n").unwrap();
        let (stirred, told) = desk.round();
        assert!(stirred, "the window still hears of its documents: {n}");
        assert_eq!(told, None, "{n}");
        assert!(desk.waiting.0.is_some(), "{n}");
    }

    std::fs::remove_dir_all(&newer).unwrap();
    let (task, op) = added("Call Ana");
    beside(&desk.paths, op);
    let saved = desk.told().unwrap();
    assert_eq!(saved.kinds, ["tasks", "docs"]);
    let mut told = desk.changes(&saved);
    told.sort_by_key(|(id, _)| *id != desk.task.to_string());
    assert_eq!(
        told,
        [
            (desk.task.to_string(), Became::Changed),
            (task.to_string(), Became::Created)
        ]
    );
    assert_eq!(desk.title(), "Buy bread");
    assert_eq!(desk.told(), None, "it is told once");
}

// The session is what a plugin reads from, so a watch that reads well still waits for it.
#[test]
fn a_session_that_fails_for_a_while_delays_no_reminder_and_the_change_is_told_once_after() {
    let mut desk = desk();
    let began = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(600);
    let earlier = jiff::Timestamp::now() - jiff::SignedDuration::from_secs(120);
    let at = earlier.to_zoned_datetime(jiff::tz::TimeZone::system());
    let due = DateSpec::floating(at.datetime(), at.time_zone().iana_name().unwrap_or("UTC"));
    let patch = TaskPatch {
        reminders: Some(vec![due]),
        ..Default::default()
    };
    beside(
        &desk.paths,
        Op::TaskUpdate {
            id: desk.task,
            d: patch,
        },
    );
    for n in 0..3 {
        desk.waiting.begins(true, &mut desk.watching);
        let now = jiff::Timestamp::now();
        let (owed, read, _) = desk.watching.owed(&desk.paths, began, now);
        assert!(read);
        assert_eq!(owed.len(), 1, "{n}");
        desk.waiting.ends(&mut desk.watching, |written, _, _| {
            assert_eq!(written.tasks.len(), 1, "{n}");
            false
        });
    }

    let saved = desk.told().unwrap();
    assert_eq!(
        desk.changes(&saved),
        [(desk.task.to_string(), Became::Changed)]
    );
    assert_eq!(desk.told(), None, "it is told once");
}

#[test]
fn a_telling_that_breaks_leaves_the_change_waiting_and_the_watch_alive() {
    let mut desk = desk();
    desk.waiting.begins(true, &mut desk.watching);
    beside(&desk.paths, renamed(desk.task, "Buy bread"));
    look(&mut desk.watching, &desk.paths);
    desk.waiting.ends(&mut desk.watching, |_, _, _| {
        panic!("the store broke the reading")
    });

    let saved = desk.told().unwrap();
    assert_eq!(
        desk.changes(&saved),
        [(desk.task.to_string(), Became::Changed)]
    );
}

impl Desk {
    // Hears of documents, and reads only those of a folder; with none, it reads no document at all.
    fn reads_only(&mut self, folder: Option<Ulid>) {
        let mut granted = vec![grant("events.hear", Reach::Event("docs".to_owned()))];
        granted.extend(folder.map(|id| grant("docs.read", Reach::Folder(id.to_string()))));
        self.record.declared.clone_from(&granted);
        self.record.granted = granted;
        self.approved = Approved::default();
        assert!(self.approved.open(self.record.clone()));
        self.hearing.set(&["docs".to_owned()]);
    }

    fn hears_of_docs(&mut self) -> bool {
        let saved = self.told().expect("a document was written");
        assert_eq!(saved.kinds, ["docs"]);
        !saved.docs.is_empty()
    }
}

#[test]
fn a_plugin_hears_of_a_document_only_while_it_reaches_it_before_or_after() {
    let mut desk = desk();
    let (mine, theirs) = (folder(&desk.paths, "Mine"), folder(&desk.paths, "Theirs"));
    let (inside, file) = paper(&desk.paths, Some(mine));
    let (outside, other) = paper(&desk.paths, Some(theirs));
    look(&mut desk.watching, &desk.paths);
    desk.reads_only(Some(mine));
    let into = |at: Ulid| Filed {
        folder: Some(Some(at)),
        ..Default::default()
    };

    beside(&desk.paths, Op::DocLock { id: outside });
    assert!(!desk.hears_of_docs(), "it never reached that one");
    beside(&desk.paths, Op::DocUnlock { id: outside });
    tisty_core::docs::write(&desk.paths.docs(), &other, "# Changed\n").unwrap();
    assert!(!desk.hears_of_docs(), "nor its words");

    tisty_core::docs::write(&desk.paths.docs(), &file, "# Changed\n").unwrap();
    assert!(desk.hears_of_docs(), "its words changed on the disk alone");
    beside(
        &desk.paths,
        Op::DocMove {
            id: inside,
            d: into(theirs),
        },
    );
    assert!(desk.hears_of_docs(), "it reached it before");
    beside(
        &desk.paths,
        Op::DocMove {
            id: outside,
            d: into(mine),
        },
    );
    assert!(desk.hears_of_docs(), "it reaches it now");
}

#[test]
fn a_plugin_that_reads_no_document_never_hears_that_one_was_saved() {
    let mut desk = desk();
    let (id, _) = paper(&desk.paths, None);
    look(&mut desk.watching, &desk.paths);
    desk.reads_only(None);

    beside(&desk.paths, Op::DocLock { id });
    assert!(!desk.hears_of_docs());
}

#[test]
fn a_folder_is_told_only_to_whoever_reaches_it() {
    let mut desk = desk();
    let (mine, theirs) = (folder(&desk.paths, "Mine"), folder(&desk.paths, "Theirs"));
    look(&mut desk.watching, &desk.paths);
    desk.reads_only(Some(mine));

    beside(&desk.paths, Op::FolderDelete { id: theirs });
    assert!(!desk.hears_of_docs());
    beside(&desk.paths, Op::FolderDelete { id: mine });
    assert!(desk.hears_of_docs());
}

#[test]
fn the_state_the_plugins_were_told_of_is_let_go_once_they_hear() {
    let mut desk = desk();
    beside(&desk.paths, renamed(desk.task, "Buy bread"));

    assert!(desk.told().is_some());
    assert!(desk.watching.left.is_none());
}

#[test]
fn a_plugin_hears_when_a_folder_above_its_own_is_archived_or_brought_back_and_not_when_renamed() {
    let mut desk = desk();
    let (above, mine) = (folder(&desk.paths, "Above"), folder(&desk.paths, "Mine"));
    paper(&desk.paths, Some(mine));
    let into = Filed {
        folder: Some(Some(above)),
        ..Default::default()
    };
    beside(&desk.paths, Op::FolderMove { id: mine, d: into });
    look(&mut desk.watching, &desk.paths);
    desk.reads_only(Some(mine));

    let name = "Over".to_owned();
    beside(
        &desk.paths,
        Op::FolderRename {
            id: above,
            d: tisty_core::event::Name { name },
        },
    );
    assert!(!desk.hears_of_docs(), "nothing it reads changed");
    beside(&desk.paths, Op::FolderArchive { id: above });
    assert!(desk.hears_of_docs(), "what it read is out of its reach");
    beside(&desk.paths, Op::FolderUnarchive { id: above });
    assert!(desk.hears_of_docs(), "and back in it");
}
