use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::event::{Event, LogAdd, TaskAdd};
use tisty_core::{Config, DeviceId, Op, Paths, Store};
use ulid::Ulid;

mod person;

struct Served {
    home: TempDir,
}

impl Served {
    fn new() -> Self {
        let served = Self {
            home: tempfile::tempdir().unwrap(),
        };
        person::Person::at(served.home.path()).lets_the_agent_in();
        served
    }

    fn paths(&self) -> Paths {
        Paths::new(
            self.home.path().join("data"),
            self.home.path().join("config"),
        )
    }

    fn agent_writes(&self, client: &str, when: &str, op: Op) {
        let paths = self.paths();
        let agent = Config::load_or_init(&paths).unwrap().agent_id.unwrap();
        let mut store = Store::open(paths.store(), agent.clone())
            .unwrap()
            .signing_with(tisty_core::signing::mine(&paths, &agent));
        let mut one = Event::new(DeviceId(agent.0.clone()), when.parse().unwrap(), op);
        one.via = Some(client.to_string());
        store.append_event(&one).unwrap();
    }

    fn catch_up_as(&self, client: &str) -> Value {
        let greeting = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                        "clientInfo": { "name": client, "version": "1" } },
        });
        let asking = json!({
            "jsonrpc": "2.0", "id": 2, "method": "tools/call",
            "params": { "name": "workspace_catch_up", "arguments": {} },
        });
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
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        {
            let mut pipe = child.stdin.take().unwrap();
            writeln!(pipe, "{greeting}").unwrap();
            writeln!(pipe, "{asking}").unwrap();
        }
        let out = child.wait_with_output().unwrap();
        let answers: Vec<Value> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect(line))
            .collect();
        let said = answers[1]["result"].clone();
        assert_ne!(said["isError"], true, "{said}");
        let cursor = said["structuredContent"]["cursor"]
            .as_str()
            .unwrap()
            .to_string();
        serde_json::from_str(&said.to_string().replace(&cursor, "[cursor]")).unwrap()
    }
}

fn adds(id: u128, title: &str) -> Op {
    Op::TaskAdd {
        id: Ulid(id),
        d: TaskAdd::new(title, "a0"),
    }
}

fn notes(id: u128, note: u128) -> Op {
    Op::TaskLog {
        id: Ulid(id),
        d: LogAdd::new(Ulid(note), "a note"),
    }
}

fn two_clients_on_two_tasks() -> Served {
    let served = Served::new();
    served.agent_writes(
        "claude-code",
        "2026-11-11T10:00:00Z",
        adds(1, "Ship the export"),
    );
    served.agent_writes("codex", "2026-11-11T10:30:00Z", adds(2, "Fix the sync lag"));
    served.agent_writes("claude-code", "2026-11-11T11:00:00Z", notes(1, 101));
    served.agent_writes("codex", "2026-11-11T11:30:00Z", notes(2, 102));
    served
}

#[test]
fn catching_up_as_claude_code_picks_up_its_own_task_and_hears_codex_by_name() {
    let served = two_clients_on_two_tasks();

    insta::assert_json_snapshot!(served.catch_up_as("claude-code"));
}

#[test]
fn catching_up_as_codex_picks_up_its_own_task_and_hears_nothing_new_from_claude_code() {
    let served = two_clients_on_two_tasks();

    insta::assert_json_snapshot!(served.catch_up_as("codex"));
}
