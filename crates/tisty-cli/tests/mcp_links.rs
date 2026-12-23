use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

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
            .arg("mcp")
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        writeln!(child.stdin.take().unwrap(), "{asked}").unwrap();
        let out = child.wait_with_output().unwrap();
        let said: Value =
            serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
        assert_ne!(said["result"]["isError"], json!(true), "{said}");
        said["result"]["structuredContent"].clone()
    }

    fn task(&self, title: &str) -> String {
        let said = self.call("task_create", json!({ "for": "agent", "title": title }));
        said["id"].as_str().unwrap().to_string()
    }

    fn written_for(&self, task: &str, words: &str) -> String {
        let data = self.home.path().join("data");
        let store = data.join("store");
        let events = tisty_core::store::read_all(&store).unwrap();
        let state = tisty_core::State::replay(&events);
        let id: tisty_core::model::TaskId = task.parse().unwrap();
        let op = tisty_core::task_docs::made(
            &data.join("docs"),
            &tisty_core::history::Writer::now(&data, None),
            &state,
            id,
            id,
            "",
            None,
        )
        .unwrap();
        let tisty_core::Op::DocAdd { d, .. } = &op else {
            panic!("a task's document is added");
        };
        let file = d.file.clone();
        tisty_core::docs::write(
            &data.join("docs"),
            &file,
            &format!("{}\n{words}\n", tisty_core::task_docs::seed(id)),
        )
        .unwrap();
        let device = events.last().unwrap().device.clone();
        tisty_core::Store::open(&store, device)
            .unwrap()
            .append(op)
            .unwrap();
        file
    }
}

fn the_doc_in(link: &str) -> &str {
    let (_, rest) = link.rsplit_once("](").unwrap();
    let address = rest.strip_suffix(')').unwrap();
    tisty_core::address::doc_asked(address).unwrap()
}

#[test]
fn a_document_made_in_a_folder_comes_back_with_a_link_for_the_person() {
    let served = Served::new();
    served.person().makes_folder("Trabajo", None, None);

    let said = served.call(
        "doc_create",
        json!({ "body": "# Plan semanal\n\nTexto.", "folder": "Trabajo" }),
    );

    let id = said["doc"].as_str().unwrap();
    assert_eq!(
        said["link_for_the_person"],
        format!("[Plan semanal](tisty://doc/trabajo/plan-semanal?id={id})"),
        "{said}"
    );
    assert_eq!(
        said["for_the_person"], "the document \"Plan semanal\", in the folder Trabajo",
        "{said}"
    );
    assert_eq!(
        the_doc_in(said["link_for_the_person"].as_str().unwrap()),
        id
    );
}

#[test]
fn a_document_made_outside_any_folder_links_by_its_title_alone() {
    let served = Served::new();

    let said = served.call("doc_create", json!({ "body": "# Suelto\n\nTexto." }));

    let id = said["doc"].as_str().unwrap();
    assert_eq!(
        said["link_for_the_person"],
        format!("[Suelto](tisty://doc/suelto?id={id})"),
        "{said}"
    );
    assert_eq!(
        said["for_the_person"], "the document \"Suelto\", outside any folder",
        "{said}"
    );
}

#[test]
fn a_page_made_under_a_book_links_with_the_book_in_its_path() {
    let served = Served::new();
    served.person().makes_folder("Trabajo", None, None);
    let book = served.call(
        "doc_create",
        json!({ "body": "# Actas\n\nLibro.", "folder": "Trabajo" }),
    );
    let book = book["doc"].as_str().unwrap();

    let said = served.call(
        "doc_create",
        json!({ "body": "# Marzo\n\nPágina.", "page_of": book }),
    );

    let id = said["doc"].as_str().unwrap();
    assert_eq!(
        said["link_for_the_person"],
        format!("[Marzo](tisty://doc/trabajo/actas/marzo?id={id})"),
        "{said}"
    );
    assert!(
        said["for_the_person"].as_str().unwrap().contains("Marzo"),
        "{said}"
    );
    assert_eq!(
        the_doc_in(said["link_for_the_person"].as_str().unwrap()),
        id
    );
}

#[test]
fn a_title_with_brackets_is_escaped_in_the_link() {
    let served = Served::new();

    let said = served.call("doc_create", json!({ "body": "# Notas [1]\n\nTexto." }));

    let id = said["doc"].as_str().unwrap();
    assert_eq!(said["title"], "Notas [1]", "{said}");
    assert_eq!(
        said["link_for_the_person"],
        format!("[Notas \\[1\\]](tisty://doc/notas-1?id={id})"),
        "{said}"
    );
    assert_eq!(
        said["for_the_person"], "the document \"Notas [1]\", outside any folder",
        "{said}"
    );
    assert_eq!(
        the_doc_in(said["link_for_the_person"].as_str().unwrap()),
        id
    );
}

#[test]
fn a_patch_and_an_append_come_back_with_the_link_of_the_document() {
    let served = Served::new();
    served.person().makes_folder("Trabajo", None, None);
    let made = served.call(
        "doc_create",
        json!({ "body": "# Plan semanal\n\nTexto viejo.", "folder": "Trabajo" }),
    );
    let id = made["doc"].as_str().unwrap();
    let wanted = format!("[Plan semanal](tisty://doc/trabajo/plan-semanal?id={id})");

    let patched = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": id, "old": "Texto viejo.", "content": "Texto nuevo." }),
    );
    let appended = served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": id, "content": "Más." }),
    );

    for said in [&patched, &appended] {
        assert_eq!(said["link_for_the_person"], wanted, "{said}");
        assert_eq!(
            said["for_the_person"], "the document \"Plan semanal\", in the folder Trabajo",
            "{said}"
        );
        assert_eq!(
            the_doc_in(said["link_for_the_person"].as_str().unwrap()),
            id
        );
    }
}

#[test]
fn an_edit_on_the_page_of_a_task_links_to_the_task() {
    let served = Served::new();
    let task = served.task("Rina's booster");
    let file = served.written_for(&task, "## Description\n\nMis palabras.");

    let patched = served.call(
        "doc_edit",
        json!({ "mode": "patch", "doc": file, "old": "Mis palabras.", "content": "Otras." }),
    );
    let appended = served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": file, "content": "Algo más.", "under": "Description" }),
    );

    for said in [&patched, &appended] {
        assert_eq!(
            said["link_for_the_person"],
            format!("[Rina's booster](tisty://task?id={task})"),
            "{said}"
        );
        assert_eq!(
            said["for_the_person"], "the page of the task \"Rina's booster\", in the inbox",
            "{said}"
        );
    }
}

#[test]
fn a_task_made_comes_back_with_a_link_to_it_with_its_brackets_escaped() {
    let served = Served::new();

    let said = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Pagar [luz]" }),
    );

    let id = said["id"].as_str().unwrap();
    assert_eq!(
        said["link_for_the_person"],
        format!("[Pagar \\[luz\\]](tisty://task?id={id})"),
        "{said}"
    );
    assert!(
        said["for_the_person"]
            .as_str()
            .unwrap()
            .contains("the task"),
        "{said}"
    );
}

#[test]
fn a_task_made_for_the_person_links_by_its_title() {
    let served = Served::new();

    let said = served.call("task_create", json!({ "for": "person", "title": "Llamar" }));

    let id = said["id"].as_str().unwrap();
    assert_eq!(
        said["link_for_the_person"],
        format!("[Llamar](tisty://task?id={id})"),
        "{said}"
    );
}

#[test]
fn a_task_said_done_comes_back_with_a_link_to_it() {
    let served = Served::new();
    let task = served.task("migrate the reader");

    let said = served.call(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Moved it over." }),
    );

    assert_eq!(
        said["link_for_the_person"],
        format!("[migrate the reader](tisty://task?id={task})"),
        "{said}"
    );
    assert_eq!(said["id"], task.as_str(), "{said}");
}

#[test]
fn a_task_said_not_to_be_done_comes_back_with_a_link_to_it() {
    let served = Served::new();
    let task = served.task("old reader");

    let said = served.call(
        "task_resolve",
        json!({ "outcome": "not_doing", "task": task, "body": "Gone upstream." }),
    );

    assert_eq!(
        said["link_for_the_person"],
        format!("[old reader](tisty://task?id={task})"),
        "{said}"
    );
}

const FENCED: &str = "~~~\nx\n~~~";

#[test]
fn a_document_with_no_title_is_linked_as_untitled_and_never_by_its_id() {
    let served = Served::new();
    let file = served.person().writes_doc(FENCED);

    let said = served.call(
        "doc_edit",
        json!({ "mode": "append", "doc": file, "content": FENCED }),
    );

    let link = said["link_for_the_person"].as_str().unwrap();
    assert!(link.starts_with("[Untitled document]("), "{said}");
    assert!(!link.starts_with(&format!("[{file}")), "{said}");
    assert_eq!(the_doc_in(link), file, "{said}");
}

#[test]
fn the_link_for_the_person_pasted_into_a_description_is_stored_as_a_reference() {
    let served = Served::new();
    served.person().makes_folder("Trabajo", None, None);
    let made = served.call(
        "doc_create",
        json!({ "body": "# Plan semanal\n\nTexto.", "folder": "Trabajo" }),
    );
    let doc = made["doc"].as_str().unwrap();
    let pasted = made["link_for_the_person"].as_str().unwrap();

    let said = served.call(
        "task_create",
        json!({ "for": "agent", "title": "Follow the plan", "description": format!("Start from {pasted}.") }),
    );

    let linked = &said["references"]["linked"];
    assert_eq!(linked[0]["title"], json!("Plan semanal"), "{said}");
    let read = served.call("workspace_read", json!({ "task": said["id"] }));
    let text = read.to_string();
    assert!(text.contains(&format!("tisty:doc/{doc}")), "{text}");
    assert!(!text.contains("tisty://doc"), "{text}");
    let kept = read["kept"].as_array().expect("kept");
    let target = format!("tisty:doc/{doc}");
    assert!(
        kept.iter().any(|one| one["target"] == json!(target)),
        "{read}"
    );
}
