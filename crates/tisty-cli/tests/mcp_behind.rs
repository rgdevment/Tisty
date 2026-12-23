use std::collections::BTreeMap;
use std::io::Write;
use std::path::PathBuf;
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
        let person = person::Person::at(served.home.path());
        person.begins("algo mio");
        person.lets_the_agent_in();
        served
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

    fn done(&self, name: &str, args: Value) -> Value {
        let answer = self.call(name, args);
        assert_ne!(answer["result"]["isError"], true, "{answer}");
        assert!(answer.get("error").is_none(), "{answer}");
        answer["result"]["structuredContent"].clone()
    }

    fn data(&self) -> PathBuf {
        self.home.path().join("data")
    }

    fn wrote(&self, body: &str) -> String {
        self.done("doc_create", json!({ "body": body, "anyway": true }))["doc"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn read(&self, doc: &str) -> Value {
        self.done("workspace_read", json!({ "doc": doc }))
    }

    fn task(&self) -> String {
        self.done(
            "task_create",
            json!({ "for": "agent", "title": "Rina's booster" }),
        )["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    fn on_disk(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut found = BTreeMap::new();
        let mut folders: Vec<PathBuf> = ["docs", "attachments", "store"]
            .iter()
            .map(|one| self.data().join(one))
            .collect();
        while let Some(folder) = folders.pop() {
            for one in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
                let at = one.path();
                if at.is_dir() {
                    folders.push(at);
                } else if !tisty_core::docs::a_lock(&one.file_name().to_string_lossy()) {
                    found.insert(at.clone(), std::fs::read(&at).unwrap());
                }
            }
        }
        found
    }

    fn a_newer_machine_syncs(&self) {
        tisty_core::crossing::saw_newer(
            &self.data(),
            tisty_core::event::SCHEMA_VERSION + 1,
            "dev_b",
        );
    }

    // The same call has to go through once the note is gone, or its refusal proves nothing.
    fn held_until_updated(&self, name: &str, args: Value) {
        let before = self.on_disk();
        self.a_newer_machine_syncs();

        let answer = self.call(name, args.clone());

        assert_eq!(answer["result"]["isError"], true, "{name} {args}: {answer}");
        let said = answer["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            said.contains("writes with a newer Tisty"),
            "{name} {args}: {said}"
        );
        assert_eq!(self.on_disk(), before, "{name} {args} changed the disk");

        tisty_core::crossing::none_newer(&self.data());
        self.done(name, args.clone());
        assert_ne!(self.on_disk(), before, "{name} {args} writes nothing");
    }
}

const BOOK: &str = "# Book\n\nThe first words.\n";

#[test]
fn an_assistant_creates_no_document_or_page_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);

    served.held_until_updated(
        "doc_create",
        json!({ "body": "# Another\n\nwords.", "anyway": true }),
    );
    served.held_until_updated(
        "doc_create",
        json!({ "body": "# A page", "page_of": book, "anyway": true }),
    );
}

#[test]
fn an_assistant_changes_no_body_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);

    served.held_until_updated(
        "doc_edit",
        json!({ "mode": "append", "doc": book, "content": "A last line." }),
    );
    served.held_until_updated(
        "doc_edit",
        json!({ "mode": "patch", "doc": book, "old": "first words", "content": "second words" }),
    );
    let print = served.read(&book)["print"].clone();
    served.held_until_updated(
        "doc_edit",
        json!({ "mode": "rewrite", "doc": book, "print": print, "content": "# Book\n\nAll anew." }),
    );
    served.held_until_updated("doc_edit", json!({ "mode": "restore", "doc": book }));
}

#[test]
fn an_assistant_edits_no_table_behind_a_newer_machine() {
    let served = Served::new();
    let doc = served.wrote("# Compras\n\n| Producto | Precio |\n| --- | --- |\n| Arroz | 1290 |\n");

    served.held_until_updated(
        "doc_edit_table",
        json!({ "action": "add_row", "doc": doc, "values": { "Producto": "Aceite" } }),
    );
}

#[test]
fn an_assistant_writes_on_no_task_page_behind_a_newer_machine() {
    let served = Served::new();
    let task = served.task();
    let id: tisty_core::model::TaskId = task.parse().unwrap();
    let source = tempfile::tempdir().unwrap();
    let at = source.path().join("page.md");
    std::fs::write(
        &at,
        format!("{}\nWords from outside.\n", tisty_core::task_docs::seed(id)),
    )
    .unwrap();
    served.held_until_updated(
        "file_transfer",
        json!({ "action": "import_doc", "path": at }),
    );
    let page = format!("t_{}-0001", task.to_ascii_lowercase());

    served.held_until_updated(
        "doc_edit",
        json!({ "mode": "append", "doc": page, "content": "Added at the end." }),
    );
    served.held_until_updated(
        "doc_edit",
        json!({ "mode": "patch", "doc": page, "old": "from outside", "content": "from inside" }),
    );
}

#[test]
fn an_assistant_hangs_no_page_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);
    let loose = served.wrote("# Loose\n\napart.");

    served.held_until_updated(
        "doc_organize",
        json!({ "action": "add_page", "docs": [loose], "parent": book }),
    );
}

#[test]
fn an_assistant_marks_no_document_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);

    served.held_until_updated(
        "doc_annotate",
        json!({ "action": "flag", "docs": [book], "reason": "obsolete", "body": "This one is out of date." }),
    );
    served.held_until_updated(
        "doc_annotate",
        json!({ "action": "archive", "docs": [book] }),
    );
}

#[test]
fn an_assistant_brings_in_no_file_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);
    let task = served.task();
    let source = tempfile::tempdir().unwrap();
    let file = |name: &str, body: &str| {
        let at = source.path().join(name);
        std::fs::write(&at, body).unwrap();
        at
    };

    served.held_until_updated(
        "file_transfer",
        json!({ "action": "attach", "doc": book, "path": file("one.txt", "one") }),
    );
    served.held_until_updated(
        "file_transfer",
        json!({ "action": "attach", "task": task, "path": file("two.txt", "two") }),
    );
    served.held_until_updated(
        "file_transfer",
        json!({ "action": "import_doc", "path": file("notes.md", "# Notes\n\nfrom outside.\n") }),
    );
}

#[test]
fn an_assistant_still_reads_behind_a_newer_machine() {
    let served = Served::new();
    let book = served.wrote(BOOK);
    served.a_newer_machine_syncs();

    let body = served.read(&book)["body"].clone();

    assert!(body.as_str().unwrap().contains("first words"), "{body}");
}
