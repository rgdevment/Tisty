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
        let root = self.home.path();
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

fn proposed(talk: &mut Connection, title: &str) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": title, "list": "Personal", "steps": ["one", "two"] }),
    );
    shown(&said)["id"].as_str().unwrap().to_string()
}

#[test]
fn the_trail_of_a_task_tells_its_chapters() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.adds_step(id, "Write it");
    person.adds_step(id, "Send it");
    person.ticks(id, 1);
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let trail = shown(&said)["trail"].as_array().unwrap();
    let chapters: Vec<&str> = trail
        .iter()
        .map(|one| one["chapter"].as_str().unwrap())
        .collect();
    assert_eq!(chapters, ["born", "planned", "planned", "ticked"], "{said}");
    assert_eq!(trail[1]["text"], "Write it");
    assert!(shown(&said).get("trail_earlier").is_none());
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("Its trail, latest 4"), "{told}");
}

#[test]
fn a_trail_asked_for_a_document_is_refused() {
    let served = Served::new();
    let doc = served.person().writes_doc("# Recetas\n\narroz\n");
    let mut talk = served.connect();

    let said = talk.refused("workspace_read", json!({ "doc": doc, "view": "trail" }));

    assert!(said.contains("task"), "{said}");
}

#[test]
fn a_ref_on_a_task_not_kept_in_layers_is_refused_and_the_task_reads_as_before() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    served.person().kept_before_layers();
    let said = talk.refused("workspace_read", json!({ "task": task, "ref": "s-abc123" }));

    assert!(said.contains("kept in layers"), "{said}");
    served.person().kept_before_layers();
    let plain = talk.call("workspace_read", json!({ "task": task }));
    assert_eq!(
        shown(&plain)["steps"].as_array().unwrap().len(),
        2,
        "{plain}"
    );
    assert!(shown(&plain).get("steps_left").is_none());
}

#[test]
fn the_layered_actions_are_not_available_yet() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    for action in ["discard", "undiscard", "important", "unimportant"] {
        let said = talk.refused(
            "task_edit_steps",
            json!({ "action": action, "task": task, "step": "one" }),
        );
        assert!(
            said.contains(&format!("`{action}` is not available yet.")),
            "{said}"
        );
    }
}

#[test]
fn the_layered_params_are_not_available_yet() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    let said = talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "one", "why": "Not needed" }),
    );
    assert!(said.contains("`why` is not available yet."), "{said}");

    for (param, held) in [
        ("step", json!("s-abc123")),
        ("record", json!({ "kind": "pr", "title": "A PR" })),
    ] {
        let said = talk.refused(
            "task_note",
            json!({ "action": "add", "task": task, "body": "A note", param: held }),
        );
        assert!(
            said.contains(&format!("`{param}` is not available yet.")),
            "{said}"
        );
    }
}

#[test]
fn a_step_is_ticked_by_its_ref_and_by_its_words_alike() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);
    let steps = served.person().state().tasks[&id].steps.clone();
    let written = steps[0].id.to_string().to_ascii_lowercase();
    let by_ref = format!("s-{}", &written[20..]);

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": by_ref.to_ascii_uppercase() }),
    );
    let state = served.person().state();
    assert!(
        state.tasks[&id].steps[0].done,
        "the first step was not ticked"
    );
    assert!(!state.tasks[&id].steps[1].done);

    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "two" }),
    );
    assert!(served.person().state().tasks[&id].steps[1].done);
}

#[test]
fn a_step_named_by_a_ref_nobody_goes_by_is_not_ticked() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");
    let id = person::task(&task);

    talk.refused(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "s-zzzzzz" }),
    );

    assert!(
        served.person().state().tasks[&id]
            .steps
            .iter()
            .all(|one| !one.done)
    );
}

#[test]
fn a_trail_masks_a_local_path_and_says_so() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.notes(
        id,
        "See C:\\Users\\someone\\Documents\\x.pdf and /home/someone/y.pdf",
    );
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let whole = shown(&said).to_string();
    assert!(!whole.contains("someone"), "{whole}");
    assert!(whole.contains("[path]"), "{whole}");
    assert!(shown(&said)["unpathed"].is_string(), "{whole}");
    assert!(
        !said["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("someone")
    );
}

#[test]
fn a_long_note_reads_clipped_in_the_trail_and_says_so() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.notes(id, &"long ".repeat(100));
    let mut talk = served.connect();

    let said = talk.call(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    let page = shown(&said)["trail"]
        .as_array()
        .unwrap()
        .iter()
        .find(|one| one["cut"] == true)
        .unwrap_or_else(|| panic!("no page was cut: {said}"));
    let body = page
        .as_object()
        .unwrap()
        .values()
        .filter_map(Value::as_str)
        .max_by_key(|one| one.chars().count())
        .unwrap();
    assert!(body.chars().count() <= 301, "{}", body.chars().count());
    assert!(body.ends_with('…'), "{body}");
    let told = said["content"][0]["text"].as_str().unwrap();
    assert!(told.contains("(cut)"), "{told}");
}

#[test]
fn full_on_a_task_not_kept_in_layers_is_refused_naming_full() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = proposed(&mut talk, "Plan the week");

    served.person().kept_before_layers();
    let said = talk.refused("workspace_read", json!({ "task": task, "full": true }));

    assert!(said.contains("`full`"), "{said}");
    assert!(said.contains("kept in layers"), "{said}");
}

#[test]
fn a_trail_refuses_the_keys_of_a_tasks_own_read_naming_the_key() {
    let served = Served::new();
    let id = served.person().id_of("algo mio").to_string();
    let mut talk = served.connect();

    for (key, held) in [
        ("ref", json!("s-abc123")),
        ("full", json!(true)),
        ("fields", json!(["title"])),
        ("notes", json!(3)),
    ] {
        let said = talk.refused(
            "workspace_read",
            json!({ "task": id, "view": "trail", key: held }),
        );
        assert!(said.contains(&format!("`{key}`")), "{said}");
    }
}

#[test]
fn a_hidden_task_has_no_trail_to_read() {
    let served = Served::new();
    let person = served.person();
    let id = person.id_of("algo mio");
    person.hides(id);
    let mut talk = served.connect();

    let said = talk.refused(
        "workspace_read",
        json!({ "task": id.to_string(), "view": "trail" }),
    );

    assert!(
        said.contains(&format!("no task here has the id {id}")),
        "{said}"
    );
    assert!(
        said.contains("Look it up again with `workspace_search`."),
        "{said}"
    );
}
