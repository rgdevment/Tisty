use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::policy;

use crate::person;

const RULE: &str =
    "---\nagent: Claude Code\nkind: rule\nname: prose\n---\n\n# Prose\n\nOne line per paragraph.\n";

struct Served {
    home: TempDir,
    task: String,
    page: String,
    rule: String,
    plain: String,
}

impl Served {
    fn that_keeps_documents(agents: &str) -> Self {
        let mut served = Self {
            home: tempfile::tempdir().unwrap(),
            task: String::new(),
            page: String::new(),
            rule: String::new(),
            plain: String::new(),
        };
        let person = served.person();
        person.begins("algo mio");
        person.lets_the_agent_in();
        let (_, claude) = person.keeps_agents();
        served.rule = person.writes_doc_in(RULE, claude);
        served.plain = person.writes_doc("# Paseos\n\nPaseo con Rina por el cerro.\n");

        served.task = person.captures("Pintar la reja").to_string();
        let written = served.writes_on_the_page("Comprar esmalte negro.");
        assert!(!refused(&written), "{written}");
        served.page = person
            .state()
            .docs
            .values()
            .find(|one| one.task_of.is_some())
            .unwrap()
            .file
            .clone();

        person.sets_the_policy(policy::DOC, json!({ "agents": agents }));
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
        let said: Value =
            serde_json::from_str(String::from_utf8_lossy(&out.stdout).trim()).unwrap();
        said["result"].clone()
    }

    fn writes_on_the_page(&self, words: &str) -> Value {
        self.call(
            "doc_edit",
            json!({ "doc": self.task, "mode": "append", "content": words }),
        )
    }

    fn reads(&self, file: &str) -> Value {
        self.call("workspace_read", json!({ "doc": file }))
    }
}

fn refused(result: &Value) -> bool {
    result["isError"] == json!(true)
}

#[test]
fn with_documents_kept_from_agents_a_task_s_page_is_still_read_and_written() {
    for agents in ["closed", "ask"] {
        let served = Served::that_keeps_documents(agents);

        let read = served.reads(&served.page);
        assert!(
            read.to_string().contains("esmalte negro"),
            "{agents}: {read}"
        );
        let written = served.writes_on_the_page("Lijar antes de pintar.");
        assert!(!refused(&written), "{agents}: {written}");
        let read = served.reads(&served.page);
        assert!(read.to_string().contains("Lijar antes"), "{agents}: {read}");

        assert_eq!(
            served
                .person()
                .state()
                .docs
                .values()
                .filter(|one| one.task_of.is_some())
                .count(),
            1,
            "{agents}: the page is never made again"
        );
        assert!(
            served.person().the_asks().is_empty(),
            "{agents}: nobody is asked about a task's own page"
        );
    }
}

#[test]
fn with_documents_kept_from_agents_what_agents_holds_is_still_read() {
    for agents in ["closed", "ask"] {
        let served = Served::that_keeps_documents(agents);

        let read = served.reads(&served.rule);

        assert!(
            read.to_string().contains("One line per paragraph"),
            "{agents}: {read}"
        );
        assert!(served.person().the_asks().is_empty(), "{agents}");
    }
}

#[test]
fn with_documents_kept_from_agents_a_document_of_the_person_s_stays_out_of_sight() {
    for (agents, seen, asks) in [("closed", false, 0), ("ask", false, 1), ("open", true, 0)] {
        let served = Served::that_keeps_documents(agents);

        let read = served.reads(&served.plain);
        assert_eq!(read.to_string().contains("Rina"), seen, "{agents}: {read}");
        let found = served.call("workspace_search", json!({ "query": "Rina" }));
        assert_eq!(
            found.to_string().contains(&served.plain),
            seen,
            "{agents}: {found}"
        );

        assert_eq!(served.person().the_asks().len(), asks, "{agents}");
    }
}
