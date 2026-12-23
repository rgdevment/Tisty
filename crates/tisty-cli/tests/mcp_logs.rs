use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

const CANARY: &str = "zqcanary7Hx9";

struct Served {
    home: TempDir,
}

struct Heard {
    out: String,
    err: String,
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

    fn talk(&self, said: &[String]) -> Heard {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TISTY_LOG", "all")
            .env("NO_COLOR", "1")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .arg("mcp")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut asks = child.stdin.take().unwrap();
            for one in said {
                writeln!(asks, "{one}").unwrap();
            }
        }
        let out = child.wait_with_output().unwrap();
        Heard {
            out: String::from_utf8(out.stdout).unwrap(),
            err: String::from_utf8_lossy(&out.stderr).into_owned(),
        }
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.home.path().join("config/private/tisty.log")).unwrap()
    }
}

fn greeting() -> String {
    json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "claude-code", "version": "1" } },
    })
    .to_string()
}

fn call(id: u64, name: &str, args: Value) -> String {
    json!({
        "jsonrpc": "2.0", "id": id, "method": "tools/call",
        "params": { "name": name, "arguments": args },
    })
    .to_string()
}

fn answers(heard: &Heard) -> Vec<Value> {
    heard
        .out
        .lines()
        .map(|line| serde_json::from_str(line).unwrap_or_else(|_| panic!("not JSON: {line}")))
        .collect()
}

fn lines_saying<'a>(log: &'a str, said: &str) -> Vec<&'a str> {
    log.lines().filter(|line| line.contains(said)).collect()
}

#[test]
fn stdout_carries_only_json_rpc_whatever_the_log_is_told() {
    let served = Served::new();
    let said = vec![
        greeting(),
        "{not json".to_string(),
        json!([{ "jsonrpc": "2.0", "id": 3, "method": "ping" }]).to_string(),
        json!({ "jsonrpc": "2.0", "id": 4, "method": "no/such" }).to_string(),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string(),
        call(5, "no_such_tool", json!({})),
        call(
            6,
            "task_create",
            json!({ "for": "agent", "title": "x", "nope": 1 }),
        ),
        call(7, "workspace_search", json!({})),
        call(
            8,
            "task_create",
            json!({ "for": "agent", "title": "a task" }),
        ),
        json!({ "jsonrpc": "2.0", "id": 9, "method": "resources/read",
                "params": { "uri": "tisty://nowhere" } })
        .to_string(),
    ];

    let heard = served.talk(&said);

    assert!(heard.err.is_empty(), "stderr: {}", heard.err);
    let answers = answers(&heard);
    assert_eq!(answers.len(), 9, "{}", heard.out);
    for one in &answers {
        assert_eq!(one["jsonrpc"], "2.0", "{one}");
        assert!(one.get("id").is_some(), "{one}");
        assert!(
            one.get("result").is_some() ^ one.get("error").is_some(),
            "{one}"
        );
    }
    let log = served.log();
    assert!(
        !lines_saying(&log, "the door answered a tool").is_empty(),
        "{log}"
    );
}

#[test]
fn every_tool_call_leaves_its_name_result_time_and_size() {
    let served = Served::new();
    let said = vec![
        greeting(),
        call(2, "workspace_search", json!({})),
        call(
            3,
            "task_create",
            json!({ "for": "agent", "title": "x", "nope": 1 }),
        ),
        call(4, "no_such_tool", json!({})),
        call(5, "workspace_read", json!({ "doc": "nothing-here" })),
    ];

    served.talk(&said);
    let log = served.log();

    let ok = lines_saying(&log, "the door answered a tool");
    assert_eq!(ok.len(), 1, "{log}");
    for fact in [
        "TRACE",
        "tool=workspace_search",
        "result=ok",
        "ms=",
        "bytes=",
    ] {
        assert!(ok[0].contains(fact), "{fact} missing in {}", ok[0]);
    }
    let away = lines_saying(&log, "the door turned a tool away");
    let shape = away
        .iter()
        .find(|line| line.contains("tool=task_create"))
        .unwrap_or_else(|| panic!("{log}"));
    for fact in [
        "WARN",
        "result=refused",
        "by=arguments",
        "code=shape",
        "ms=",
        "bytes=",
    ] {
        assert!(shape.contains(fact), "{fact} missing in {shape}");
    }
    let missing = away
        .iter()
        .find(|line| line.contains("tool=workspace_read"))
        .unwrap_or_else(|| panic!("{log}"));
    assert!(missing.contains("code=notFound"), "{missing}");
    let unknown = lines_saying(&log, "the door was spoken to in a way it does not know");
    assert!(
        unknown.iter().any(|line| line.contains("WARN")
            && line.contains("tool=unknown")
            && line.contains("code=32602")),
        "{log}"
    );
}

#[test]
fn a_call_the_store_cannot_take_is_failed_with_the_store_s_code() {
    let served = Served::new();
    tisty_core::crossing::saw_newer(
        &served.home.path().join("data"),
        tisty_core::event::SCHEMA_VERSION + 1,
        "dev_b",
    );

    served.talk(&[
        greeting(),
        call(2, "task_create", json!({ "for": "agent", "title": "x" })),
    ]);

    let log = served.log();
    let away = lines_saying(&log, "the door turned a tool away");
    assert!(
        away.iter().any(|line| line.contains("WARN")
            && line.contains("tool=task_create")
            && line.contains("result=failed")
            && line.contains("code=behindAPeer")),
        "{log}"
    );
}

#[test]
fn a_call_with_no_agent_let_in_is_refused() {
    let served = Served::new();
    person::Person::at(served.home.path()).shuts_the_agent_out();

    served.talk(&[greeting(), call(2, "workspace_search", json!({}))]);

    let log = served.log();
    let away = lines_saying(&log, "the door turned a tool away");
    assert!(
        away.iter()
            .any(|line| line.contains("result=refused") && line.contains("code=noAgent")),
        "{log}"
    );
}

#[test]
fn json_rpc_mistakes_are_logged_by_their_kind() {
    let served = Served::new();

    served.talk(&[
        "{not json".to_string(),
        json!([]).to_string(),
        json!({ "jsonrpc": "2.0", "id": 4, "method": "no/such" }).to_string(),
    ]);

    let log = served.log();
    let unread = lines_saying(&log, "the door was sent a line it could not read");
    assert!(
        unread
            .iter()
            .any(|line| line.contains("kind=") && line.contains("code=32700")),
        "{log}"
    );
    let batch = lines_saying(&log, "the door was sent a batch");
    assert!(
        batch.iter().any(|line| line.contains("code=32600")),
        "{log}"
    );
}

#[test]
fn what_an_agent_writes_or_asks_never_reaches_the_log() {
    let served = Served::new();
    let long = format!("{CANARY} {}", "x".repeat(20_000));
    let first = served.talk(&[
        greeting(),
        call(
            2,
            "task_create",
            json!({ "for": "agent", "title": CANARY, "description": CANARY,
                                        "steps": [CANARY] }),
        ),
        call(
            3,
            "doc_create",
            json!({ "body": format!("# {CANARY}\n\n{CANARY} body"), "anyway": true }),
        ),
    ]);
    let answered = answers(&first);
    let task =
        answered.iter().find(|one| one["id"] == 2).unwrap()["result"]["structuredContent"]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{}", first.out))
            .to_string();
    let doc =
        answered.iter().find(|one| one["id"] == 3).unwrap()["result"]["structuredContent"]["doc"]
            .as_str()
            .unwrap_or_else(|| panic!("{}", first.out))
            .to_string();

    served.talk(&[
        greeting(),
        call(2, "task_note", json!({ "action": "add", "task": task, "body": CANARY })),
        call(3, "task_create", json!({ "for": "agent", "title": long })),
        call(4, "task_create", json!({ "for": "agent", "title": CANARY, CANARY: CANARY })),
        call(5, "workspace_search", json!({ "query": CANARY })),
        call(6, "workspace_read", json!({ "doc": doc })),
        call(7, "workspace_read", json!({ "task": task })),
        call(8, "workspace_read", json!({ "doc": CANARY })),
        call(9, "doc_edit", json!({ "doc": doc, "mode": "append", "content": CANARY })),
        call(10, CANARY, json!({ "title": CANARY })),
        json!({ "jsonrpc": "2.0", "id": 11, "method": "prompts/get",
                "params": { "name": CANARY, "arguments": { "topic": CANARY } } })
        .to_string(),
        json!({ "jsonrpc": "2.0", "id": 12, "method": "resources/read",
                "params": { "uri": format!("tisty://doc/{CANARY}") } })
        .to_string(),
        json!({ "jsonrpc": "2.0", "id": 14, "method": CANARY }).to_string(),
        format!("{{\"jsonrpc\":\"2.0\",\"id\":13,\"method\":\"tools/call\",\"params\":{{\"name\":\"{CANARY}\""),
    ]);

    let log = served.log();
    let lowered = log.to_lowercase();
    assert!(
        !lowered.contains(&CANARY.to_lowercase()),
        "the canary reached the log:\n{log}"
    );
    assert!(!log.contains(&task), "a task's id reached the log:\n{log}");
    assert!(
        !log.contains(&doc),
        "a document's id reached the log:\n{log}"
    );
    assert!(
        lines_saying(&log, "the door answered a tool").len() >= 5,
        "{log}"
    );
    assert!(
        lines_saying(&log, "the door turned a tool away").len() >= 2,
        "{log}"
    );
    assert!(!lines_saying(&log, "tool=unknown").is_empty(), "{log}");
}

#[test]
fn the_same_refusal_in_a_loop_folds_into_one_line() {
    let served = Served::new();
    let again: Vec<String> = (2..12)
        .map(|id| {
            call(
                id,
                "task_create",
                json!({ "for": "agent", "title": "x", "nope": 1 }),
            )
        })
        .collect();

    served.talk(&[vec![greeting()], again].concat());

    let log = served.log();
    let away = lines_saying(&log, "the door turned a tool away");
    assert!(
        (1..=3).contains(&away.len()),
        "ten identical refusals left {} lines:
{log}",
        away.len()
    );
}
