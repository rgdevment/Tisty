use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        served.person().begins("algo mio");
        served.person().lets_the_agent_in();
        served
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn connect(&self) -> Connection {
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty.arg("mcp").env_remove("LC_ALL");
        self.connected(tisty)
    }

    fn session(&self) -> Connection {
        self.connected(apart())
    }

    fn connected(&self, mut command: Command) -> Connection {
        let root = self.home.path();
        let mut child = command
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let into = child.stdin.take().unwrap();
        let from = BufReader::new(child.stdout.take().unwrap());
        Connection {
            child,
            into: Some(into),
            from,
            next: 0,
        }
    }

    fn page_name(&self, task: &str) -> String {
        let state = self.person().state();
        tisty_core::task_docs::of(&state, person::task(task))
            .expect("the task has a page")
            .file
            .clone()
    }

    fn page(&self, task: &str) -> String {
        let state = self.person().state();
        let id = person::task(task);
        let kept = tisty_core::task_docs::of(&state, id).expect("the task has a page");
        let root = self.home.path().join("data");
        tisty_core::docs::read(
            &tisty_core::Paths::new(root, self.home.path().join("config")).docs(),
            &kept.file,
        )
        .unwrap()
    }
}

#[cfg(windows)]
fn apart() -> Command {
    use std::os::windows::process::CommandExt;
    let mut shell = Command::new("cmd");
    shell.raw_arg(format!(
        "/d /s /c \"\"{}\" mcp\"",
        env!("CARGO_BIN_EXE_tisty")
    ));
    shell
}

#[cfg(not(windows))]
fn apart() -> Command {
    let mut shell = Command::new("/bin/sh");
    shell.args(["-c", "\"$0\" mcp; :", env!("CARGO_BIN_EXE_tisty")]);
    shell
}

struct Connection {
    child: Child,
    into: Option<ChildStdin>,
    from: BufReader<ChildStdout>,
    next: u64,
}

impl Connection {
    fn answer(&mut self, name: &str, args: Value) -> Value {
        self.next += 1;
        let asked = json!({
            "jsonrpc": "2.0", "id": self.next, "method": "tools/call",
            "params": { "name": name, "arguments": args },
        });
        let into = self.into.as_mut().unwrap();
        writeln!(into, "{asked}").unwrap();
        into.flush().unwrap();
        let mut line = String::new();
        self.from.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }

    fn call(&mut self, name: &str, args: Value) -> Value {
        let said = self.answer(name, args);
        assert_ne!(said["isError"], true, "{name}: {said}");
        said
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let said = self.answer(name, args);
        assert_eq!(said["isError"], true, "{name} should be refused: {said}");
        said["content"][0]["text"].as_str().unwrap().to_string()
    }
}

// Ending at the close of its input, it writes what coverage counted; a killed process never does.
impl Drop for Connection {
    fn drop(&mut self) {
        drop(self.into.take());
        let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while matches!(self.child.try_wait(), Ok(None)) && std::time::Instant::now() < until {
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn shown(said: &Value) -> &Value {
    &said["structuredContent"]
}

fn proposes(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Move payments to v2",
            "steps": ["Sign", "Upload", "Resume a cut upload"],
            "list": "Work",
        }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

fn states(talk: &mut Connection, task: &str, state: &str) -> Value {
    talk.call(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": state }),
    )
}

fn refused_state(talk: &mut Connection, task: &str, state: &str) -> String {
    talk.refused(
        "task_edit_steps",
        json!({ "action": "set_state", "task": task, "state": state }),
    )
}

#[test]
fn a_second_connection_cannot_write_the_state_of_a_task_another_one_leads_until_it_reads_it() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    second.call("workspace_read", json!({ "task": task }));
    let refused = refused_state(&mut second, &task, "Second wrote this.");
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("First wrote this."));
    assert!(!served.page(&task).contains("Second wrote this."));

    let refused = second.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );

    second.call("workspace_read", json!({ "task": task }));
    let ticked = second.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Sign" }),
    );
    assert_eq!(shown(&ticked)["ticked"], 1, "{ticked}");
    states(&mut second, &task, "Second wrote this.");
    assert!(served.page(&task).contains("Second wrote this."));

    let refused = refused_state(&mut first, &task, "First again.");
    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("Second wrote this."));
}

#[test]
fn a_connection_may_write_the_state_once_the_lead_connection_has_closed() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");
    drop(first);

    let mut third = served.session();
    states(&mut third, &task, "Third wrote this.");

    assert!(served.page(&task).contains("Third wrote this."));
}

#[test]
fn two_connections_started_by_the_same_process_are_one_session() {
    let served = Served::new();
    let mut first = served.connect();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.connect();
    states(&mut second, &task, "Second wrote this.");

    assert!(served.page(&task).contains("Second wrote this."));
}

#[test]
fn rewriting_the_state_on_the_page_of_a_task_another_session_leads_is_put_back() {
    let served = Served::new();
    let mut first = served.session();
    let task = proposes(&mut first);
    states(&mut first, &task, "First wrote this.");

    let mut second = served.session();
    let refused = second.refused(
        "doc_edit",
        json!({ "doc": served.page_name(&task), "mode": "patch",
            "old": "First wrote this.", "content": "Second wrote this." }),
    );

    assert!(
        refused.contains("another session on this computer leads"),
        "{refused}"
    );
    assert!(served.page(&task).contains("First wrote this."));
    assert!(!served.page(&task).contains("Second wrote this."));
}
