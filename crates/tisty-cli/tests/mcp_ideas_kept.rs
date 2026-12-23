use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::policy;
use tisty_core::policy::asks::Reach;

use crate::person;

const SHEET: &str = "---\nview: notes\nbrainstorm: on\n---\n\n# Lluvia de ideas\n\n> [!IDEA] 2026-06-14 08:12 · pink\n> Comprar entradas del concierto de julio\n";

const KEPT: &str = "The person keeps Ideas from agents";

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

    fn that_keeps(agents: &str) -> Self {
        let served = Self::new();
        served
            .person()
            .sets_the_policy(policy::IDEAS, json!({ "agents": agents }));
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

    fn jots(&self, idea: &str) -> Value {
        self.call(
            "doc_edit",
            json!({ "doc": "Ideas", "mode": "append", "content": idea }),
        )
    }

    fn starts_a_sheet(&self) -> Value {
        self.call(
            "doc_create",
            json!({ "body": "---\nbrainstorm: on\n---\n\n# Ideas\n\n- Plantar un limonero\n" }),
        )
    }

    fn sheets(&self) -> Vec<String> {
        self.person()
            .state()
            .docs
            .values()
            .filter(|one| one.brainstorm)
            .map(|one| one.file.clone())
            .collect()
    }

    fn body(&self, file: &str) -> String {
        let root = self.home.path();
        let paths = tisty_core::Paths::new(root.join("data"), root.join("config"));
        tisty_core::docs::read(&paths.docs(), file).unwrap()
    }
}

fn refused(result: &Value) -> bool {
    result["isError"] == json!(true)
}

#[test]
fn a_sheet_kept_from_agents_is_never_made_twice_nor_jotted_on() {
    for agents in ["closed", "ask"] {
        let served = Served::that_keeps(agents);
        let sheet = served.person().writes_doc(SHEET);

        for said in [served.jots("Plantar un limonero"), served.starts_a_sheet()] {
            assert!(refused(&said), "{agents}: {said}");
            assert!(said.to_string().contains(KEPT), "{agents}: {said}");
            assert!(!said.to_string().contains(&sheet), "{agents}: {said}");
            assert!(!said.to_string().contains("Lluvia"), "{agents}: {said}");
        }

        assert_eq!(served.sheets(), [sheet.as_str()], "{agents}");
        assert_eq!(served.body(&sheet), SHEET, "{agents}");
    }
}

#[test]
fn ideas_kept_from_agents_answers_the_same_with_a_sheet_and_without_one() {
    for agents in ["closed", "ask"] {
        let without = Served::that_keeps(agents);
        let with = Served::that_keeps(agents);
        with.person().writes_doc(SHEET);

        assert_eq!(without.jots("Uno"), with.jots("Uno"), "{agents}");
        assert_eq!(without.starts_a_sheet(), with.starts_a_sheet(), "{agents}");
        let read = json!({ "doc": "Ideas" });
        assert_eq!(
            without.call("workspace_read", read.clone()),
            with.call("workspace_read", read),
            "{agents}"
        );
        assert!(without.sheets().is_empty(), "{agents}");
    }
}

#[test]
fn catching_up_never_invites_an_agent_to_start_a_sheet_it_is_kept_from() {
    let served = Served::that_keeps("closed");
    served.person().writes_doc(SHEET);

    let caught = served.call("workspace_resume", json!({}));

    assert!(!refused(&caught), "{caught}");
    assert_eq!(caught["structuredContent"]["ideas"], Value::Null);
    assert!(
        !caught.to_string().contains("no Ideas sheet yet"),
        "{caught}"
    );
}

#[test]
fn the_name_ideas_asks_for_the_sheet_whatever_its_title_and_a_yes_lets_it_in() {
    let served = Served::that_keeps("ask");
    let sheet = served.person().writes_doc(SHEET);

    assert!(refused(&served.jots("Plantar un limonero")));
    let asks = served.person().the_asks();
    assert_eq!(asks.len(), 1, "{asks:?}");
    let state = served.person().state();
    assert_eq!(state.docs[&asks[0].1.doc].file, sheet);

    served
        .person()
        .answers_the_ask(asks[0].0, true, Reach::Once);
    let jotted = served.jots("Plantar un limonero");
    assert!(!refused(&jotted), "{jotted}");
    assert!(served.body(&sheet).contains("Plantar un limonero"));
    assert_eq!(served.sheets(), [sheet.as_str()]);

    assert!(refused(&served.jots("Otra más")), "a yes for once is spent");
}

#[test]
fn ideas_left_open_still_makes_the_one_sheet() {
    let served = Served::new();

    assert!(!refused(&served.jots("Plantar un limonero")));
    assert!(!refused(&served.jots("Pintar la reja")));

    let sheets = served.sheets();
    assert_eq!(sheets.len(), 1);
    assert!(served.body(&sheets[0]).contains("Pintar la reja"));
}
