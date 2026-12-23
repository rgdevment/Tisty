use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;
use person::dual;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        let person = served.person();
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
    }

    fn page_in(&self, read: &Value) -> String {
        dual::page_body(read, |file| {
            self.call("workspace_read", json!({ "doc": file }))
        })
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn call(&self, name: &str, args: Value) -> Value {
        let root = self.home.path();
        let asked = json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap()
    }

    // Calls one after the other through a single server process, as one client's conversation.
    fn session(&self, calls: &[(&str, Value)]) -> Vec<Value> {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut pipe = child.stdin.take().unwrap();
        for (at, (name, args)) in calls.iter().enumerate() {
            let asked = json!({
                "jsonrpc": "2.0", "id": at + 1, "method": "tools/call",
                "params": { "name": name, "arguments": args },
            });
            writeln!(pipe, "{asked}").unwrap();
        }
        drop(pipe);
        let out = child.wait_with_output().unwrap();
        let said: Vec<Value> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter_map(|line| serde_json::from_str(line).ok())
            .collect();
        (1..=calls.len())
            .map(|id| said.iter().find(|one| one["id"] == id).unwrap().clone())
            .collect()
    }

    // A digest as a real client sends it: the page read whole first, in the same conversation.
    fn digests(&self, args: Value) -> Value {
        let task = args["doc"].as_str().unwrap().to_string();
        let file = self.task(&task)["document"]["file"]
            .as_str()
            .unwrap()
            .to_string();
        let mut said = self.session(&[
            ("workspace_read", json!({ "doc": file })),
            ("doc_edit", args),
        ]);
        said.pop().unwrap()
    }

    fn filed(&self, title: &str) -> String {
        said(&self.call("task_create", json!({ "for": "agent", "title": title })))["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn paper(&self, body: &str) -> String {
        said(&self.call("doc_create", json!({ "body": body, "anyway": true })))["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn task(&self, id: &str) -> Value {
        said(&self.call("workspace_read", json!({ "task": id }))).clone()
    }
}

fn said(answer: &Value) -> &Value {
    &answer["result"]["structuredContent"]
}

fn refused(answer: &Value) -> String {
    assert_eq!(
        answer["result"]["isError"], true,
        "it went through: {answer}"
    );
    answer["result"]["content"][0]["text"]
        .as_str()
        .unwrap()
        .to_string()
}

fn went(answer: &Value) {
    assert!(answer["result"]["isError"].is_null(), "{answer}");
}

#[test]
fn a_task_an_agent_filed_hangs_under_another_and_is_let_go_again() {
    let served = Served::new();
    let whole = served.filed("Release 2.0");
    let part = served.filed("Write the notes");

    went(&served.call("task_update", json!({ "task": &part, "part_of": &whole })));
    assert_eq!(served.task(&part)["part_of"], whole.as_str());

    went(&served.call("task_update", json!({ "task": &part, "part_of": null })));
    assert!(served.task(&part)["part_of"].is_null());
}

#[test]
fn the_persons_task_hangs_under_one_an_agent_filed() {
    let served = Served::new();
    let whole = served.filed("Release 2.0");
    let persons = served.person().captures("pack the boxes");

    went(&served.call(
        "task_update",
        json!({ "task": persons.to_string(), "part_of": &whole }),
    ));

    assert_eq!(
        served.person().state().tasks[&persons]
            .part_of
            .map(|one| one.to_string()),
        Some(whole)
    );
}

#[test]
fn hanging_is_refused_where_the_window_refuses_it_and_where_the_person_has_not_decided() {
    let served = Served::new();
    let whole = served.filed("Release 2.0");
    let part = served.filed("Write the notes");
    let other = served.filed("Tag the build");
    went(&served.call("task_update", json!({ "task": &part, "part_of": &whole })));

    let itself = refused(&served.call("task_update", json!({ "task": &other, "part_of": &other })));
    assert!(itself.contains("itself"), "{itself}");
    let under_a_part =
        refused(&served.call("task_update", json!({ "task": &other, "part_of": &part })));
    assert!(under_a_part.contains("one level"), "{under_a_part}");
    let holding =
        refused(&served.call("task_update", json!({ "task": &whole, "part_of": &other })));
    assert!(holding.contains("parts of its own"), "{holding}");

    went(&served.call(
        "task_resolve",
        json!({ "outcome": "done", "task": &other, "body": "tagged" }),
    ));
    let pending = refused(&served.call("task_update", json!({ "task": &part, "part_of": &other })));
    assert!(pending.contains("has not decided"), "{pending}");
}

#[test]
fn a_closed_task_takes_no_part_and_the_persons_open_one_does() {
    let served = Served::new();
    let part = served.filed("Write the notes");
    let closed = served.filed("Old release");
    served.person().closes(person::task(&closed));
    let persons = served.person().captures("the person's plan");

    let shut = refused(&served.call("task_update", json!({ "task": &part, "part_of": &closed })));
    assert!(shut.contains("closed"), "{shut}");
    went(&served.call(
        "task_update",
        json!({ "task": &part, "part_of": persons.to_string() }),
    ));
    assert_eq!(served.task(&part)["part_of"], persons.to_string());
}

#[test]
fn a_part_of_the_persons_whole_moves_and_is_let_go() {
    let served = Served::new();
    let elsewhere = served.filed("Release 2.0");
    let persons = served.person().captures("move house");
    let part = served.person().adds_part(persons, "book the van");

    went(&served.call(
        "task_update",
        json!({ "task": part.to_string(), "part_of": &elsewhere }),
    ));
    assert_eq!(
        served.task(&part.to_string())["part_of"],
        elsewhere.as_str()
    );
    went(&served.call(
        "task_update",
        json!({ "task": part.to_string(), "part_of": null }),
    ));
    assert_eq!(served.person().state().tasks[&part].part_of, None);
}

#[test]
fn letting_the_persons_part_go_leaves_its_list_alone() {
    let served = Served::new();
    served.person().adds_list("Work");
    let whole = served.filed("Release 2.0");
    went(&served.call("task_update", json!({ "task": &whole, "list": "Work" })));
    let persons = served.person().captures("book the van");
    went(&served.call(
        "task_update",
        json!({ "task": persons.to_string(), "part_of": &whole }),
    ));

    went(&served.call(
        "task_update",
        json!({ "task": persons.to_string(), "part_of": null }),
    ));

    assert!(served.task(&persons.to_string())["list"].is_null());
}

#[test]
fn a_list_is_chosen_for_any_task() {
    let served = Served::new();
    served.person().adds_list("Work");
    let mine = served.filed("Write the notes");
    let persons = served.person().captures("pack the boxes");

    went(&served.call("task_update", json!({ "task": &mine, "list": "Work" })));
    went(&served.call(
        "task_update",
        json!({ "task": persons.to_string(), "list": "Work" }),
    ));

    assert_eq!(served.task(&mine)["list"], "Work");
    assert_eq!(served.task(&persons.to_string())["list"], "Work");
}

#[test]
fn moving_needs_somewhere_to_move_to() {
    let served = Served::new();
    let mine = served.filed("Write the notes");

    let nowhere = refused(&served.call("task_update", json!({ "task": &mine })));
    assert!(nowhere.contains("`list`"), "{nowhere}");
}

#[test]
fn open_steps_handed_on_leave_one_task_and_join_the_other() {
    let served = Served::new();
    let from = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Release", "steps": ["tag it", "write the notes", "ship"] }),
    );
    let from = said(&from)["id"].as_str().unwrap().to_string();
    let to = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Docs", "steps": ["outline"] }),
    );
    let to = said(&to)["id"].as_str().unwrap().to_string();

    went(&served.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": &from, "step": "write the notes", "to": &to }),
    ));

    let texts = |read: &Value| -> Vec<String> {
        read["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| one["text"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(texts(&served.task(&from)), ["tag it", "ship"]);
    assert_eq!(texts(&served.task(&to)), ["outline", "write the notes"]);
    let page = served.page_in(&served.task(&to));
    assert!(page.contains("write the notes"), "the page agrees: {page}");
}

#[test]
fn a_ticked_step_among_those_handed_on_moves_none() {
    let served = Served::new();
    let from = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Release", "steps": ["tag it", "ship"] }),
    );
    let from = said(&from)["id"].as_str().unwrap().to_string();
    let to = served.filed("Docs");
    went(&served.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": &from, "step": "tag it" }),
    ));

    let ticked = refused(&served.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": &from, "steps": ["tag it", "ship"], "to": &to }),
    ));
    assert!(ticked.contains("ticked"), "{ticked}");
    assert!(
        served.task(&to)["steps"]
            .as_array()
            .is_none_or(Vec::is_empty)
    );
}

#[test]
fn steps_go_to_the_persons_task_too() {
    let served = Served::new();
    let from = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Release", "steps": ["ship"] }),
    );
    let from = said(&from)["id"].as_str().unwrap().to_string();
    let persons = served.person().captures("the person's plan");

    went(&served.call(
        "task_edit_steps",
        json!({ "action": "remove", "task": &from, "step": "ship", "to": persons.to_string() }),
    ));

    assert_eq!(
        served.task(&persons.to_string())["steps"][0]["text"],
        "ship"
    );
    assert!(
        served.task(&from)["steps"]
            .as_array()
            .is_none_or(Vec::is_empty)
    );
}

#[test]
fn copies_of_one_thing_are_marked_in_one_call_alike() {
    let served = Served::new();
    let kept = served.paper("# Login\n\nHow it works.");
    let one = served.paper("# Login notes\n\nThe same.");
    let two = served.paper("# Login, again\n\nThe same.");

    let marked = served.call(
        "doc_annotate",
        json!({ "action": "flag",
            "docs": [&one, &two],
            "reason": "duplicate_of",
            "instead": &kept,
            "body": "what Login says already",
        }),
    );
    went(&marked);

    let state = served.person().state();
    let marks: Vec<_> = state
        .docs
        .values()
        .filter_map(|doc| doc.flagged.clone())
        .collect();
    assert_eq!(marks.len(), 2);
    assert_eq!(marks[0].at, marks[1].at, "one click settles the set");
    assert!(
        marks
            .iter()
            .all(|one| one.reason.as_deref() == Some("duplicate_of"))
    );
    assert!(
        marks
            .iter()
            .all(|one| one.instead.as_deref() == Some(kept.as_str()))
    );
}

#[test]
fn in_a_set_one_marked_already_is_skipped_and_named() {
    let served = Served::new();
    let one = served.paper("# Draft one\n\nscratch");
    let two = served.paper("# Draft two\n\nscratch");
    went(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one], "reason": "scratch", "body": "a scratch" }),
    ));

    let again = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one, &two], "reason": "scratch", "body": "scratches" }),
    );
    went(&again);

    assert_eq!(said(&again)["skipped"], json!([one]));
    assert_eq!(said(&again)["doc"], json!([two]));
}

#[test]
fn a_reason_that_points_elsewhere_needs_somewhere_that_exists() {
    let served = Served::new();
    let one = served.paper("# Draft\n\nscratch");

    let nowhere = refused(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one], "reason": "moved", "body": "moved" }),
    ));
    assert!(nowhere.contains("`instead`"), "{nowhere}");
    let missing = refused(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one], "reason": "moved", "instead": "zz-0000", "body": "moved" }),
    ));
    assert!(missing.contains("no document or task"), "{missing}");
    let task = served.filed("Login work");
    went(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one], "reason": "moved", "instead": &task, "body": "moved to the task" }),
    ));
}

#[test]
fn a_reason_not_in_the_list_is_refused() {
    let served = Served::new();
    let one = served.paper("# Draft\n\nscratch");

    let odd = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&one], "reason": "boring", "body": "dull" }),
    );
    assert_eq!(odd["result"]["isError"], true, "{odd}");
}

#[test]
fn a_document_an_agent_wrote_is_compacted_and_says_so() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let done = served.call(
        "doc_edit",
        json!({ "mode": "compact",
            "doc": &doc,
            "print": print,
            "content": "# Login\n\nOne. Two.\n",
        }),
    );
    went(&done);
    assert!(said(&done)["size"]["after"].as_u64() < said(&done)["size"]["before"].as_u64());
    assert_eq!(said(&done)["dropped"], json!([]));

    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(read["compacted"]["at"].is_string(), "{read}");
    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));
    let back = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(
        back["body"].as_str().unwrap().contains("Session 1"),
        "{back}"
    );
    assert!(
        back["compacted"].is_null(),
        "going back settles the mark: {back}"
    );
}

#[test]
fn a_document_the_person_began_is_compacted_only_when_they_asked() {
    let served = Served::new();
    let doc = served
        .person()
        .writes_doc("# Recipes\n\nSoup.\n\n## Soup\n\nSoup.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    let asked = |asked: bool| {
        json!({
            "doc": &doc,
            "print": print,
            "mode": "compact",
            "person_asked": asked,
            "content": "# Recipes\n\n## Soup\n\nSoup.\n",
        })
    };

    let theirs = refused(&served.call("doc_edit", asked(false)));
    assert!(theirs.contains("begun by the person"), "{theirs}");
    went(&served.call("doc_edit", asked(true)));
}

#[test]
fn compacting_needs_a_document_to_compact() {
    let served = Served::new();

    let nothing = refused(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "content": "# Login\n\nOne.", }),
    ));
    assert!(nothing.contains("`doc`"), "{nothing}");
}

#[test]
fn a_new_document_on_a_subject_already_kept_is_refused_naming_it() {
    let served = Served::new();
    let first = served.paper("# Inicio de sesión\n\nCómo funciona.");

    let again = refused(&served.call(
        "doc_create",
        json!({ "body": "# TIS-42 · inicio de sesion\n\nOtra vez." }),
    ));
    assert!(again.contains(&first), "{again}");
    assert!(again.contains("Inicio de sesión"), "{again}");

    went(&served.call(
        "doc_create",
        json!({ "body": "# TIS-42 · inicio de sesion\n\nOtra vez.", "anyway": true }),
    ));
}

#[test]
fn only_open_documents_hold_a_subject_and_pages_never_do() {
    let served = Served::new();
    let put_away = served.paper("# Login\n\nOld.");
    went(&served.call(
        "doc_annotate",
        json!({ "action": "archive", "docs": [&put_away ]}),
    ));
    went(&served.call("doc_create", json!({ "body": "# Login\n\nNew." })));

    let marked = served.paper("# Billing\n\nOld.");
    went(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&marked], "reason": "obsolete", "body": "retired" }),
    ));
    went(&served.call("doc_create", json!({ "body": "# Billing\n\nNew." })));

    let one = served.paper("# Search\n\nA.");
    let two = served.paper("# Export\n\nB.");
    went(&served.call(
        "doc_create",
        json!({ "body": "# Overview\n\nA.", "page_of": &one }),
    ));
    went(&served.call(
        "doc_create",
        json!({ "body": "# Overview\n\nB.", "page_of": &two }),
    ));
}

#[test]
fn a_refused_import_leaves_no_file_behind() {
    let served = Served::new();
    served.paper("# Login\n\nHow it works.");
    let from = tempfile::tempdir_in(std::env::temp_dir()).unwrap();
    std::fs::write(from.path().join("shot.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    std::fs::write(
        from.path().join("login.md"),
        "# Login\n\n![shot](shot.png)\n",
    )
    .unwrap();
    let shelf = served.home.path().join("data").join("attachments");

    let again = refused(&served.call(
        "file_transfer",
        json!({ "action": "import_doc", "path": from.path().join("login.md").to_str().unwrap() }),
    ));

    assert!(again.contains("already holds that subject"), "{again}");
    assert!(served.person().state().kept.is_empty());
    assert_eq!(files_under(&shelf), 0);
}

#[test]
fn an_import_refused_once_its_files_are_copied_takes_back_only_those_it_copied() {
    let served = Served::new();
    let from = tempfile::tempdir_in(std::env::temp_dir()).unwrap();
    std::fs::write(from.path().join("shot.png"), b"\x89PNG\r\n\x1a\n").unwrap();
    std::fs::write(from.path().join("fresh.png"), b"\x89PNG\r\n\x1a\n\0").unwrap();
    std::fs::write(
        from.path().join("shots.md"),
        "# Shots\n\n![shot](shot.png)\n",
    )
    .unwrap();
    went(&served.call(
        "file_transfer",
        json!({ "action": "import_doc", "path": from.path().join("shots.md").to_str().unwrap() }),
    ));
    let shelf = served.home.path().join("data").join("attachments");
    assert_eq!(files_under(&shelf), 1);
    let docs = served.person().state().docs.len();
    let head = "# Long\n\n![shot](shot.png) ![fresh](fresh.png)\n\n";
    let filler = "a".repeat(64_000 - head.chars().count() - 1);
    std::fs::write(from.path().join("long.md"), format!("{head}{filler}\n")).unwrap();

    let long = refused(&served.call(
        "file_transfer",
        json!({ "action": "import_doc", "path": from.path().join("long.md").to_str().unwrap() }),
    ));

    assert!(long.contains("characters"), "{long}");
    assert_eq!(
        files_under(&shelf),
        1,
        "the file kept before stays, the new one goes"
    );
    assert_eq!(served.person().state().kept.len(), 1);
    assert_eq!(served.person().state().docs.len(), docs);
}

#[test]
fn a_compacted_document_takes_no_other_write_until_the_person_decides() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact",
            "doc": &doc,
            "print": print,
            "content": "# Login\n\nOne. Two.\n",
        }),
    ));
    let now = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let added = refused(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &doc, "content": "Three." }),
    ));
    let edited = refused(&served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "One. Two.", "content": "One, two." }),
    ));
    let whole = refused(&served.call(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": &doc, "print": now, "content": "# Login\n\nOne.\n" }),
    ));
    for told in [&added, &edited, &whole] {
        assert!(told.contains("waits for the person"), "{told}");
    }

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));
    let back = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(
        back["body"].as_str().unwrap().contains("Session 1"),
        "{back}"
    );
    assert!(back["compacted"].is_null(), "{back}");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &doc, "content": "Three." }),
    ));
}

#[test]
fn the_person_keeping_a_compaction_in_the_conversation_lets_the_next_write_through() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact",
            "doc": &doc,
            "print": print,
            "content": "# Login\n\nOne. Two.\n",
        }),
    ));

    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &doc, "content": "Three.", "keep_compaction": true }),
    ));

    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(read["compacted"].is_null(), "{read}");
    assert!(read["body"].as_str().unwrap().contains("Three."), "{read}");
}

#[test]
fn a_compaction_that_loses_a_link_is_refused_naming_it() {
    let served = Served::new();
    let other = served.paper("# Tokens\n\nHow they are kept.\n");
    let doc = served.paper(&format!(
        "# Login\n\nOne, see https://example.com/old and [tokens](tisty:doc/{other}).\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n"
    ));
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let lost = refused(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));

    assert!(lost.contains("nowhere in the new one"), "{lost}");
    assert!(lost.contains("https://example.com/old"), "{lost}");
    assert!(lost.contains(&format!("tisty:doc/{other}")), "{lost}");
    assert!(lost.contains("Nothing was written"), "{lost}");
    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(read["compacted"].is_null(), "{read}");
    assert!(
        read["body"].as_str().unwrap().contains("Session 1"),
        "{read}"
    );
}

#[test]
fn a_compaction_lists_the_links_its_history_only_mentions() {
    let served = Served::new();
    let doc = served.paper(
        "# Login\n\nOne, see https://example.com/old.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n",
    );
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let done = served.call(
        "doc_edit",
        json!({ "mode": "compact",
            "doc": &doc,
            "print": print,
            "content": "# Login\n\nOne. Two.\n\n## History\n\nTook out `https://example.com/old`.\n",
        }),
    );

    went(&done);
    assert_eq!(
        said(&done)["unlinked"],
        json!(["https://example.com/old"]),
        "{done}"
    );
}

#[test]
fn a_compaction_still_the_last_write_is_corrected_and_undoes_to_the_first_body() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));
    let now = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": now, "content": "# Login\n\nOne, two.\n" }),
    ));
    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(read["compacted"]["at"].is_string(), "{read}");
    assert!(
        read["body"].as_str().unwrap().contains("One, two."),
        "{read}"
    );

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));
    let back = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    let body = back["body"].as_str().unwrap();
    assert!(body.contains("Session 1"), "{back}");
    assert!(!body.contains("One. Two."), "{back}");
    assert!(back["compacted"].is_null(), "{back}");
}

#[test]
fn a_compaction_written_over_since_is_not_compacted_again() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));
    served
        .person()
        .saves_doc(&doc, "# Login\n\nOne. Two. Three.\n");
    let now = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let again = refused(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": now, "content": "# Login\n\nOne.\n" }),
    ));
    assert!(again.contains("waits for the person"), "{again}");
}

#[test]
fn a_compaction_that_grows_the_body_says_so() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    let done = served.call(
        "doc_edit",
        json!({ "mode": "compact",
            "doc": &doc,
            "print": print,
            "content": "# Login\n\nOne, and a good deal more than there was.\n",
        }),
    );

    went(&done);
    let text = done["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("The body grew from"), "{text}");
    assert!(text.contains("say why to the person"), "{text}");
}

#[test]
fn the_outline_names_links_that_lead_nowhere() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nSee [gone](tisty:doc/zzzzzzzz-9999).\n");

    let outline = served.call("workspace_read", json!({ "doc": &doc , "view": "card" }));
    went(&outline);
    let told = said(&outline);
    assert_eq!(told["dead"][0]["to"], "tisty:doc/zzzzzzzz-9999", "{told}");
    assert_eq!(told["dead"][0]["in"], doc.as_str(), "{told}");
    let text = outline["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Links that lead nowhere (1)"), "{text}");
}

#[test]
fn links_to_nothing_or_to_documents_marked_now_need_no_line_in_the_history() {
    let served = Served::new();
    let old = served.paper("# Old plan\n\nDone long ago.");
    let doc = served.paper(&format!(
        "# Login\n\nOne.\n\n[the plan](tisty:doc/{old})\n\n[gone](tisty:doc/zzzzzzzz-0099)\n\n## Session 1\n\nTwo.\n"
    ));
    went(&served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&old], "reason": "obsolete", "body": "Its branch was merged." }),
    ));
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();

    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));
}

fn files_under(at: &std::path::Path) -> usize {
    std::fs::read_dir(at).map_or(0, |all| {
        all.flatten()
            .map(|one| match one.path().is_dir() {
                true => files_under(&one.path()),
                false => 1,
            })
            .sum()
    })
}

#[test]
fn the_assistants_notes_are_written_again_whole_and_can_be_put_back() {
    let served = Served::new();
    let task = served.filed("Login work");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried B." }),
    ));

    went(&served.digests(json!({ "mode": "digest_task_notes", "doc": &task, "content": "Digest: A and B ruled out.\n- [ ] still open" })));
    let read = served.task(&task);
    let page = read["document"].to_string();
    assert!(page.contains("Digest"), "{page}");
    assert!(!page.contains("Tried A."), "{page}");
    assert!(
        read["steps"].as_array().is_none_or(Vec::is_empty),
        "a box is no step: {read}"
    );

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &task })));
    let back = served.task(&task)["document"].to_string();
    assert!(back.contains("Tried B."), "{back}");
}

#[test]
fn replacing_is_only_for_a_task_s_page() {
    let served = Served::new();
    let doc = served.paper("# Log\n\nOne.");

    let wrong = refused(&served.call(
        "doc_edit",
        json!({ "mode": "digest_task_notes", "doc": &doc, "content": "Two." }),
    ));
    assert!(wrong.contains("task"), "{wrong}");
}

#[test]
fn the_outline_names_alike_documents_repeated_headings_and_who_began_each_page() {
    let served = Served::new();
    let book = served.paper("# Login\n\n## Tokens\n\nA.\n");
    went(&served.call(
        "doc_create",
        json!({ "body": "# Code review 1\n\n## Tokens\n\nB.\n", "page_of": &book }),
    ));
    let loose = served.paper("# Code review 1\n\nThe same review, loose.");

    let outline = served.call("workspace_read", json!({ "doc": &book , "view": "card" }));
    went(&outline);
    let told = said(&outline);
    assert_eq!(told["by"], "agent");
    assert_eq!(told["pages"][0]["by"], "agent");
    assert_eq!(told["alike"][0]["doc"], loose.as_str(), "{told}");
    assert_eq!(told["repeated"][0]["heading"], "Tokens", "{told}");
}

#[test]
fn a_new_document_outside_every_folder_is_pointed_at_the_closest_ones() {
    let served = Served::new();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Recipes" }),
    );
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Work" }),
    );

    let near = served.call(
        "doc_create",
        json!({ "body": "# Recipes for winter\n\nSoup." }),
    );
    let text = near["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("no folder"), "{text}");
    assert!(text.contains("Recipes") && !text.contains("Work"), "{text}");
    assert!(
        said(&near)["for_the_person"]
            .as_str()
            .unwrap()
            .contains("outside any folder")
    );

    let far = served.call("doc_create", json!({ "body": "# Holidays\n\nBeach." }));
    let text = far["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("nothing kept in one reads like it"), "{text}");
    assert!(
        !text.contains("Recipes") && !text.contains("Work"),
        "{text}"
    );
}

#[test]
fn two_plain_words_in_common_point_at_no_folder() {
    let served = Served::new();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Work" }),
    );
    let doc = served.paper(
        "# Meeting notes weekly

Who said what.",
    );
    served.call(
        "doc_organize",
        json!({ "action": "file", "docs": [doc], "folder": "Work" }),
    );

    let loose = served.call(
        "doc_create",
        json!({ "body": "# Meeting notes dentist

Next visit.", "anyway": true }),
    );

    let text = loose["result"]["content"][0]["text"].as_str().unwrap();
    assert!(!text.contains("Work"), "{text}");
}

#[test]
fn a_new_document_is_pointed_at_the_folder_whose_documents_read_like_it() {
    let served = Served::new();
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Projects" }),
    );
    served.call(
        "doc_organize",
        json!({ "action": "create_folder", "name": "Kitchen" }),
    );
    for body in [
        "# Plan: attachments in one place

Where they live. #attachments",
        "# Plan for the attachments bin

How they are let go. #attachments",
    ] {
        let doc = served.paper(body);
        served.call(
            "doc_organize",
            json!({ "action": "file", "docs": [doc], "folder": "Projects" }),
        );
    }

    let loose = served.call(
        "doc_create",
        json!({
            "body": "# Plan: join duplicate attachments

Keep one copy. #attachments",
            "anyway": true
        }),
    );

    let text = loose["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("closest to what these hold"), "{text}");
    assert!(
        text.contains("Projects (2 alike)") && !text.contains("Kitchen"),
        "{text}"
    );
}

#[test]
fn a_task_left_in_the_inbox_is_pointed_at_the_closest_list() {
    let served = Served::new();
    served.person().adds_list("Garden");

    let near = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Water the garden" }),
    );
    let text = near["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("closest list by name: Garden"), "{text}");
}

#[test]
fn the_new_tool_and_its_fields_are_listed() {
    let served = Served::new();
    let unknown = served.call("task_update", json!({ "task": "x", "where": "y" }));
    let said = unknown["result"]["content"][0]["text"].as_str().unwrap();
    assert!(said.contains("part_of") && said.contains("list"), "{said}");
}

fn digested(served: &Served) -> String {
    let task = said(&served.call(
        "task_create",
        json!({ "for": "agent", "title": "Login work", "steps": ["read the old flow", "write the new one"] }),
    ))["id"]
        .as_str()
        .unwrap()
        .to_string();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried B." }),
    ));
    went(&served.digests(json!({ "mode": "digest_task_notes", "doc": &task, "content": "Digest: A and B ruled out." })));
    task
}

fn page_of(served: &Served, task: &str) -> String {
    served.page_in(&served.task(task))
}

#[test]
fn a_digest_says_how_much_it_folded_and_whose_notes_they_were() {
    let served = Served::new();
    let task = served.filed("Login work");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried B." }),
    ));

    let done = served.digests(json!({ "mode": "digest_task_notes", "doc": &task, "content": "Digest: A and B ruled out." }));

    went(&done);
    let told = said(&done);
    assert_eq!(told["folded"], 2, "{told}");
    assert!(told["before"].as_u64().unwrap() > 0, "{told}");
    assert!(told["after"].as_u64().unwrap() > 0, "{told}");
    assert_eq!(told["by"].as_array().unwrap().len(), 1, "{told}");
    let text = done["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("folding 2 dated entries"), "{text}");
    assert!(text.contains("`doc_edit` (`mode: \"restore\"`)"), "{text}");
}

#[test]
fn a_digest_is_undone_even_after_later_ticks_and_notes() {
    let served = Served::new();
    let task = digested(&served);
    went(&served.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": &task, "step": "read the old flow" }),
    ));
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Then C." }),
    ));

    let back = served.call("doc_edit", json!({ "mode": "restore", "doc": &task }));

    went(&back);
    assert_eq!(said(&back)["notes_put_back"], true, "{back}");
    let page = page_of(&served, &task);
    assert!(
        page.contains("Tried A.") && page.contains("Tried B."),
        "{page}"
    );
    assert!(!page.contains("Digest"), "{page}");
    assert!(
        page.contains("Then C."),
        "a note after the digest stays: {page}"
    );
    let read = served.task(&task);
    let ticked = read["steps"].as_array().unwrap().iter().any(dual::ticked);
    assert!(ticked, "the tick stays: {read}");
}

#[test]
fn putting_the_notes_back_twice_brings_the_digest_back() {
    let served = Served::new();
    let task = digested(&served);
    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &task })));

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &task })));

    let page = page_of(&served, &task);
    assert!(page.contains("Digest"), "{page}");
    assert!(!page.contains("Tried A."), "{page}");
}

#[test]
fn a_digest_never_writes_over_notes_no_assistant_signed() {
    let served = Served::new();
    let task = served.filed("Login work");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));
    let read = served.task(&task);
    let file = read["document"]["file"].as_str().unwrap();
    let body = served.page_in(&read).replacen(
        "## Assistant notes\n\n",
        "## Assistant notes\n\nMy own words.\n\n",
        1,
    );
    served.person().saves_doc(file, &body);

    let over = refused(
        &served.digests(json!({ "mode": "digest_task_notes", "doc": &task, "content": "Digest." })),
    );

    assert!(over.contains("no assistant wrote"), "{over}");
    assert!(over.contains("«My own words.»"), "{over}");
    assert!(page_of(&served, &task).contains("My own words."));
}

#[test]
fn a_line_the_person_added_under_an_assistant_s_note_is_found_and_passes_once_carried() {
    let served = Served::new();
    let task = served.filed("Login work");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));
    let read = served.task(&task);
    let file = read["document"]["file"].as_str().unwrap();
    let body = served
        .page_in(&read)
        .replacen("Tried A.", "Tried A.\nThe client wants v1 kept.", 1);
    served.person().saves_doc(file, &body);
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried B." }),
    ));

    let over = refused(&served.digests(
        json!({ "mode": "digest_task_notes", "doc": &task, "content": "Digest: A ruled out." }),
    ));
    assert!(over.contains("«The client wants v1 kept.»"), "{over}");

    went(&served.digests(json!({ "mode": "digest_task_notes",
        "doc": &task,
        "content": "Digest: A ruled out.\nThe client wants v1 kept.",
    })));
    assert!(page_of(&served, &task).contains("The client wants v1 kept."));
}

#[test]
fn a_digest_longer_than_the_notes_should_ever_be_is_refused() {
    let served = Served::new();
    let task = served.filed("Login work");
    went(&served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried A." }),
    ));

    let long = refused(&served.digests(
        json!({ "mode": "digest_task_notes", "doc": &task, "content": "x".repeat(6_001) }),
    ));

    assert!(long.contains("at most 6000 characters"), "{long}");
    assert!(page_of(&served, &task).contains("Tried A."));
}

// One server process kept open, so what a call reads is still known to the next.
struct Conversation {
    child: std::process::Child,
    out: std::io::BufReader<std::process::ChildStdout>,
    asked: u64,
}

impl Conversation {
    fn ask(&mut self, name: &str, args: Value) -> Value {
        use std::io::BufRead;
        self.asked += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.asked, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        writeln!(self.child.stdin.as_mut().unwrap(), "{asked}").unwrap();
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        serde_json::from_str(line.trim()).unwrap()
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let _ = self.child.wait();
    }
}

impl Served {
    fn conversation(&self) -> Conversation {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let out = std::io::BufReader::new(child.stdout.take().unwrap());
        Conversation {
            child,
            out,
            asked: 0,
        }
    }

    fn page_file(&self, task: &str) -> String {
        self.task(task)["document"]["file"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn with_two_notes(&self) -> String {
        let task = self.filed("Login work");
        for note in ["Tried A.", "Tried B."] {
            went(&self.call(
                "doc_edit",
                json!({ "mode": "append", "doc": &task, "content": note }),
            ));
        }
        task
    }
}

fn digest_of(task: &str, content: &str) -> Value {
    json!({ "mode": "digest_task_notes", "doc": task, "content": content })
}

#[test]
fn a_digest_with_no_read_is_refused_naming_the_read_and_writes_nothing() {
    let served = Served::new();
    let task = served.with_two_notes();
    let file = served.page_file(&task);
    let before = page_of(&served, &task);

    let over = refused(&served.call("doc_edit", digest_of(&task, "Digest: A and B ruled out.")));

    assert!(over.contains("workspace_read"), "{over}");
    assert!(over.contains(&file), "{over}");
    assert!(over.contains("They hold"), "{over}");
    assert!(over.contains("this digest would leave"), "{over}");
    assert!(over.contains("in 2 dated entries"), "{over}");
    assert!(
        !over.contains("in parts"),
        "a short page comes whole: {over}"
    );
    assert_eq!(page_of(&served, &task), before);
}

#[test]
fn a_digest_after_reading_the_page_whole_writes_and_counts_the_other_hands() {
    let served = Served::new();
    let task = served.with_two_notes();
    let file = served.page_file(&task);
    let mut talk = served.conversation();
    went(&talk.ask("workspace_read", json!({ "doc": &file })));

    let done = talk.ask("doc_edit", digest_of(&task, "Digest: A and B ruled out."));

    went(&done);
    let told = said(&done);
    assert_eq!(told["folded"], 2, "{told}");
    assert!(told["before"].as_u64().unwrap() > 0, "{told}");
    assert!(told["after"].as_u64().unwrap() > 0, "{told}");
    assert!(told["others"].is_u64(), "{told}");
    assert!(page_of(&served, &task).contains("Digest: A and B"));
}

#[test]
fn a_digest_is_refused_when_the_page_changed_after_it_was_read() {
    let served = Served::new();
    let task = served.with_two_notes();
    let file = served.page_file(&task);
    let mut talk = served.conversation();
    went(&talk.ask("workspace_read", json!({ "doc": &file })));
    went(&talk.ask(
        "doc_edit",
        json!({ "mode": "append", "doc": &task, "content": "Tried C." }),
    ));

    let over = refused(&talk.ask("doc_edit", digest_of(&task, "Digest: A and B ruled out.")));

    assert!(over.contains("written since"), "{over}");
    assert!(over.contains("workspace_read"), "{over}");
    assert!(page_of(&served, &task).contains("Tried C."));
    assert!(!page_of(&served, &task).contains("Digest"));
}

#[test]
fn a_print_taken_from_the_task_s_index_proves_no_read() {
    let served = Served::new();
    let task = served.with_two_notes();
    let print = served.task(&task)["document"]["print"].clone();
    assert!(print.is_string(), "the task read carries a print");

    let over = refused(&served.call(
        "doc_edit",
        json!({ "mode": "digest_task_notes", "doc": &task, "print": print, "content": "Digest." }),
    ));

    assert!(over.contains("proves no read"), "{over}");
    assert!(page_of(&served, &task).contains("Tried A."));

    let stale = refused(&served.call(
        "doc_edit",
        json!({ "mode": "digest_task_notes", "doc": &task, "print": "e3b0c442", "content": "Digest." }),
    ));
    assert!(
        stale.contains("written since the `print` you sent"),
        "{stale}"
    );
}

#[test]
fn reading_with_the_current_print_answers_unchanged_and_does_not_count() {
    let served = Served::new();
    let task = served.with_two_notes();
    let file = served.page_file(&task);
    let print = said(&served.call("workspace_read", json!({ "doc": &file })))["print"].clone();
    let mut talk = served.conversation();
    let again = talk.ask("workspace_read", json!({ "doc": &file, "print": print }));
    assert_eq!(said(&again)["unchanged"], true, "{again}");

    let over = refused(&talk.ask("doc_edit", digest_of(&task, "Digest: A and B ruled out.")));

    assert!(over.contains("has not read the page whole"), "{over}");
    assert!(page_of(&served, &task).contains("Tried A."));
}

#[test]
fn a_long_page_is_read_in_parts_before_a_digest_and_the_refusal_says_so() {
    let served = Served::new();
    let task = served.filed("Login work");
    for week in 1..=10 {
        let words = format!(
            "Week {week}: the webhook retries with the old signature.
"
        )
        .repeat(30)
        .replace('\n', " ");
        went(&served.call(
            "doc_edit",
            json!({ "mode": "append", "doc": &task, "content": words }),
        ));
    }
    let file = served.page_file(&task);
    let over = refused(&served.call("doc_edit", digest_of(&task, "Digest: weeks 1 to 10.")));
    assert!(over.contains("comes in parts"), "{over}");
    assert!(
        over.contains("`chars`") && over.contains("`cursor`"),
        "{over}"
    );

    let mut talk = served.conversation();
    let mut got = talk.ask("workspace_read", json!({ "doc": &file, "chars": 4000 }));
    let print = said(&got)["print"].as_str().unwrap().to_string();
    let mut reads = 1;
    // Reading only the first part is not enough.
    let partly = refused(&talk.ask("doc_edit", digest_of(&task, "Digest: weeks 1 to 10.")));
    assert!(partly.contains("still unread"), "{partly}");
    while let Some(next) = said(&got)["next"].as_u64() {
        got = talk.ask(
            "workspace_read",
            json!({ "doc": &file, "chars": 4000, "cursor": next, "print": &print }),
        );
        went(&got);
        reads += 1;
    }
    assert!(reads > 1, "the page came in parts");

    went(&talk.ask("doc_edit", digest_of(&task, "Digest: weeks 1 to 10.")));
    assert!(page_of(&served, &task).contains("Digest: weeks 1 to 10."));
}

#[test]
fn undoing_an_undone_compaction_brings_the_compaction_back_waiting_for_the_person() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));
    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));

    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(
        read["body"].as_str().unwrap().contains("One. Two."),
        "{read}"
    );
    assert!(read["compacted"]["at"].is_string(), "{read}");
}

#[test]
fn a_compaction_the_person_kept_is_not_marked_again_when_undone_twice() {
    let served = Served::new();
    let doc = served.paper("# Login\n\nOne.\n\n## Session 1\n\nTwo.\n\n## Session 2\n\nTwo.\n");
    let print = said(&served.call("workspace_read", json!({ "doc": &doc })))["print"].clone();
    went(&served.call(
        "doc_edit",
        json!({ "mode": "compact", "doc": &doc, "print": print, "content": "# Login\n\nOne. Two.\n" }),
    ));
    went(&served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": &doc, "old": "One. Two.", "content": "One, two.", "keep_compaction": true }),
    ));

    went(&served.call("doc_edit", json!({ "mode": "restore", "doc": &doc })));

    let read = said(&served.call("workspace_read", json!({ "doc": &doc }))).clone();
    assert!(
        read["body"].as_str().unwrap().contains("One. Two."),
        "{read}"
    );
    assert!(
        read["compacted"].is_null(),
        "the person kept it already: {read}"
    );
}

#[test]
fn marking_a_translation_names_the_original_it_leaves_behind() {
    let served = Served::new();
    let es = served.paper("---\nlang: es\n---\n# Inicio de sesión\n\nUno.\n");
    let en = said(&served.call(
        "doc_create",
        json!({ "body": "# Login\n\nOne.", "translation_of": &es, "lang": "en" }),
    ))["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let stays = served.paper("# Sign-in\n\nOne, and more.\n");

    let marked = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&en], "reason": "duplicate_of", "instead": &stays, "body": "Sign-in says it all." }),
    );

    went(&marked);
    assert_eq!(said(&marked)["languages_left"], json!([es]), "{marked}");
}

#[test]
fn marking_a_document_names_its_other_languages_and_what_links_to_it() {
    let served = Served::new();
    let es = served.paper("---\nlang: es\n---\n# Inicio de sesión\n\nUno.\n");
    let en = said(&served.call(
        "doc_create",
        json!({ "body": "# Login\n\nOne.", "translation_of": &es, "lang": "en" }),
    ))["doc"]
        .as_str()
        .unwrap()
        .to_string();
    let stays = served.paper("# Sign-in\n\nOne, and more.\n");
    let pointing = served.paper(&format!("# Index\n\n[login](tisty:doc/{es})\n"));

    let marked = served.call(
        "doc_annotate",
        json!({ "action": "flag", "docs": [&es], "reason": "duplicate_of", "instead": &stays, "body": "Sign-in says it all." }),
    );

    went(&marked);
    let told = said(&marked);
    assert_eq!(told["languages_left"], json!([en]), "{told}");
    assert_eq!(told["pointed_at_by"], json!([pointing]), "{told}");
    let text = marked["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Its other languages stay unmarked"), "{text}");
    assert!(text.contains("still link to it"), "{text}");
}
