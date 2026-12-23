use std::io::Write;
use std::process::{Command, Stdio};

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
        served.person().begins("algo mio");
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn command(&self) -> Command {
        let root = self.home.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tisty"));
        command
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL");
        command
    }

    fn talk(&self, said: &[&str]) -> Vec<serde_json::Value> {
        let mut child = self
            .command()
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut pipe = child.stdin.take().unwrap();
            for one in said {
                writeln!(pipe, "{one}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        assert!(
            out.stderr.is_empty(),
            "stderr: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect()
    }

    fn call(&self, name: &str, args: serde_json::Value) -> serde_json::Value {
        let asked = serde_json::json!({
            "jsonrpc": "2.0", "id": 1, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        })
        .to_string();
        self.talk(&[&asked]).remove(0)
    }
}

fn filed(served: &Served, title: &str) -> String {
    let said = served.call(
        "task_create",
        serde_json::json!({ "for": "agent", "title": title }),
    );
    said["result"]["structuredContent"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn text(said: &serde_json::Value) -> String {
    said["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

fn says(served: &Served, id: &str, outcome: &str, body: &str) -> serde_json::Value {
    served.call(
        "task_resolve",
        serde_json::json!({ "outcome": outcome, "task": id, "body": body }),
    )
}

fn closed_by_the_person(served: &Served) -> String {
    served.person().lets_the_agent_in();
    let id = filed(served, "renew the permit");
    says(served, &id, "done", "sent the form");
    served.person().closes(person::task(&id));
    id
}

#[test]
fn an_ask_to_reopen_leaves_the_task_closed_and_tells_the_next_reader() {
    let served = Served::new();
    let id = closed_by_the_person(&served);

    let said = says(&served, &id, "reopen", "the office bounced the form");

    assert_ne!(said["result"]["isError"], true, "{said}");
    let state = served.person().state();
    let task = &state.tasks[&person::task(&id)];
    assert!(!task.is_open());
    assert!(task.reopen_asked.is_some());
    let read = served.call("workspace_read", serde_json::json!({ "task": &id }));
    let whole = read.to_string();
    assert!(whole.contains("asked to reopen"), "{whole}");
    assert!(whole.contains("the office bounced the form"), "{whole}");
}

#[test]
fn asking_twice_is_refused() {
    let served = Served::new();
    let id = closed_by_the_person(&served);
    says(&served, &id, "reopen", "it failed");

    let again = says(&served, &id, "reopen", "it failed again");

    assert_eq!(again["result"]["isError"], true, "{again}");
    assert!(text(&again).contains("waits for the person"), "{again}");
}

#[test]
fn asking_on_an_open_task_is_refused() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "still going");

    let said = says(&served, &id, "reopen", "why not");

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(text(&said).contains("open"), "{said}");
}

#[test]
fn asking_on_a_dropped_task_is_refused() {
    let served = Served::new();
    served.person().lets_the_agent_in();
    let id = filed(&served, "not any more");
    served.person().drops(person::task(&id));

    let said = says(&served, &id, "reopen", "bring it back");

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(text(&said).contains("dropped"), "{said}");
    assert!(
        served.person().state().tasks[&person::task(&id)]
            .reopen_asked
            .is_none()
    );
}

#[test]
fn a_branch_with_a_reopen_is_refused() {
    let served = Served::new();
    let id = closed_by_the_person(&served);

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "reopen", "task": &id, "body": "broke", "branch": "fix/it" }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(
        served.person().state().tasks[&person::task(&id)]
            .reopen_asked
            .is_none()
    );
}

#[test]
fn an_ask_without_a_body_is_refused() {
    let served = Served::new();
    let id = closed_by_the_person(&served);

    let said = served.call(
        "task_resolve",
        serde_json::json!({ "outcome": "reopen", "task": &id }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(text(&said).contains("body"), "{said}");
    assert!(
        served.person().state().tasks[&person::task(&id)]
            .reopen_asked
            .is_none()
    );
}

#[test]
fn once_the_person_reopens_the_agent_can_plan_and_say_done_again() {
    let served = Served::new();
    let id = closed_by_the_person(&served);
    says(&served, &id, "reopen", "the form failed");
    served.person().reopens(person::task(&id));

    let planned = served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "add", "task": &id, "steps": ["send it again"] }),
    );
    served.call(
        "task_edit_steps",
        serde_json::json!({ "action": "tick", "task": &id, "step": "send it again" }),
    );
    let done = says(&served, &id, "done", "sent it again and it went through");

    assert_ne!(planned["result"]["isError"], true, "{planned}");
    assert_ne!(done["result"]["isError"], true, "{done}");
    let task = &served.person().state().tasks[&person::task(&id)];
    assert!(task.is_open());
    assert!(task.reopen_asked.is_none());
}

#[test]
fn a_new_ask_is_refused_after_the_person_left_the_task_closed() {
    let served = Served::new();
    let id = closed_by_the_person(&served);
    says(&served, &id, "reopen", "the form failed");
    served.person().does(tisty_core::Op::TaskReopenUnask {
        id: person::task(&id),
    });

    let again = says(&served, &id, "reopen", "please");

    assert_eq!(again["result"]["isError"], true, "{again}");
    assert!(text(&again).contains("left it closed"), "{again}");
}

#[test]
fn a_note_on_a_closed_task_teaches_the_ask() {
    let served = Served::new();
    let id = closed_by_the_person(&served);

    let said = served.call(
        "task_note",
        serde_json::json!({ "action": "add", "task": &id, "body": "one more thing" }),
    );

    assert_eq!(said["result"]["isError"], true, "{said}");
    assert!(text(&said).contains("outcome: \"reopen\""), "{said}");
}
