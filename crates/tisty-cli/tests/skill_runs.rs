use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

const SECRET: &str = "secret-words-of-the-person";

struct Home {
    home: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            home: tempfile::tempdir().unwrap(),
        };
        person::Person::at(home.home.path()).begins("algo mio");
        home
    }

    fn command(&self, args: &[&str]) -> Command {
        let root = self.home.path();
        let mut command = Command::new(env!("CARGO_BIN_EXE_tisty"));
        command
            .args(args)
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }

    fn config(&self, extra: &str) {
        let at = self.home.path().join("config").join("config.toml");
        let kept = std::fs::read_to_string(&at).unwrap();
        std::fs::write(at, format!("{extra}\n{kept}")).unwrap();
    }

    fn hook(&self, moment: &str, heard: &Value) -> Output {
        self.hook_of("claude-code", moment, heard)
    }

    fn hook_of(&self, client: &str, moment: &str, heard: &Value) -> Output {
        let mut child = self.command(&["hook", client, moment]).spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(out.stdout.is_empty(), "{out:?}");
        out
    }

    fn folder(&self) -> std::path::PathBuf {
        self.home.path().join("cache").join("skill-runs")
    }

    fn written(&self) -> String {
        let mut all = String::new();
        for one in std::fs::read_dir(self.folder())
            .into_iter()
            .flatten()
            .flatten()
        {
            all.push_str(&std::fs::read_to_string(one.path()).unwrap());
        }
        all
    }

    fn lines(&self) -> Vec<Value> {
        self.written()
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    fn guide(&self, topic: &str) {
        let asked = [
            json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                    "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": { "name": "claude-code", "version": "1" } } }),
            json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
            json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                    "params": { "name": "workspace_help",
                                "arguments": { "kind": "rules", "topic": topic } } }),
        ];
        let mut child = self.command(&["mcp"]).spawn().unwrap();
        let mut stdin = child.stdin.take().unwrap();
        for one in asked {
            writeln!(stdin, "{one}").unwrap();
        }
        drop(stdin);
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
    }
}

fn skill_used() -> Value {
    json!({ "session_id": "s1", "hook_event_name": "PostToolUse", "tool_name": "Skill",
            "tool_input": { "skill": "tisty-handoff", "args": SECRET } })
}

fn typed() -> Value {
    json!({ "session_id": "s1", "hook_event_name": "UserPromptExpansion",
            "expansion_type": "slash_command", "command_name": "my-plugin:review",
            "command_args": SECRET, "prompt": format!("/my-plugin:review {SECRET}") })
}

#[test]
fn a_skill_the_agent_used_and_one_the_person_typed_leave_one_line_each() {
    let home = Home::new();
    home.hook("skill", &skill_used());
    home.hook("typed", &typed());

    let lines = home.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines[0]["skill"], "tisty-handoff");
    assert_eq!(lines[0]["by"], "agent");
    assert_eq!(lines[0]["agent"], "claude-code");
    assert_eq!(lines[1]["skill"], "my-plugin:review");
    assert_eq!(lines[1]["by"], "person");
    assert_eq!(lines[1]["agent"], "claude-code");
}

#[test]
fn what_the_person_said_never_reaches_the_file() {
    let home = Home::new();
    home.hook("skill", &skill_used());
    home.hook("typed", &typed());

    assert!(!home.written().contains(SECRET), "{}", home.written());
    assert!(!home.written().contains("prompt"), "{}", home.written());
}

#[test]
fn an_mcp_prompt_typed_by_the_person_is_not_a_skill() {
    let home = Home::new();
    let mut heard = typed();
    heard["expansion_type"] = json!("mcp_prompt");
    home.hook("typed", &heard);

    assert!(!home.folder().exists());
}

#[test]
fn a_use_is_counted_with_the_turn_hooks_off() {
    let home = Home::new();
    home.config("turn_hooks = false");
    home.hook("skill", &skill_used());
    home.hook("typed", &typed());

    assert_eq!(home.lines().len(), 2);
}

#[test]
fn a_use_is_counted_with_no_session_id() {
    let home = Home::new();
    home.hook(
        "skill",
        &json!({ "tool_name": "Skill", "tool_input": { "skill": "tisty-plan" } }),
    );
    home.hook(
        "typed",
        &json!({ "expansion_type": "slash_command", "command_name": "review" }),
    );

    assert_eq!(home.lines().len(), 2);
}

#[test]
fn nothing_is_written_with_skill_use_off() {
    let home = Home::new();
    home.config("skill_use = false");
    home.hook("skill", &skill_used());
    home.hook("typed", &typed());
    home.guide("tisty-handoff");

    assert!(!home.folder().exists());
}

#[test]
fn a_payload_from_cursor_borrowing_the_hooks_writes_nothing() {
    let home = Home::new();
    let mut heard = skill_used();
    heard["cursor_version"] = json!("2.0.0");
    home.hook("skill", &heard);
    let mut said = typed();
    said["cursor_version"] = json!("2.0.0");
    home.hook("typed", &said);

    assert!(!home.folder().exists());
}

#[test]
fn a_payload_that_names_nothing_writes_nothing() {
    let home = Home::new();
    home.hook("skill", &json!({ "tool_input": { "skill": "  " } }));
    home.hook("typed", &json!({ "command_name": "" }));
    home.hook("skill", &json!({}));

    assert!(!home.folder().exists());
}

#[test]
fn the_handoff_guide_read_over_mcp_counts_by_the_agent_that_greeted() {
    let home = Home::new();
    home.guide("handoff");
    home.guide("tisty-handoff");
    home.guide("plan");
    home.guide("nope");

    let lines = home.lines();
    assert_eq!(lines.len(), 2, "{lines:?}");
    for one in lines {
        assert_eq!(one["skill"], "tisty-handoff");
        assert_eq!(one["by"], "agent");
        assert_eq!(one["agent"], "claude-code");
    }
}

#[test]
fn a_client_that_never_said_who_it_is_counts_as_unknown() {
    let home = Home::new();
    let asked = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize",
                "params": { "protocolVersion": "2025-06-18", "capabilities": {} } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call",
                "params": { "name": "workspace_help",
                            "arguments": { "kind": "rules", "topic": "handoff" } } }),
    ];
    let mut child = home.command(&["mcp"]).spawn().unwrap();
    let mut stdin = child.stdin.take().unwrap();
    for one in asked {
        writeln!(stdin, "{one}").unwrap();
    }
    drop(stdin);
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");

    let lines = home.lines();
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert_eq!(lines[0]["skill"], "tisty-handoff");
    assert_eq!(lines[0]["by"], "agent");
    assert_eq!(lines[0]["agent"], "unknown");
}

fn others() -> Vec<(
    &'static str,
    &'static str,
    Value,
    &'static str,
    &'static str,
)> {
    vec![
        (
            "gemini-cli",
            "skill",
            json!({ "session_id": "s", "hook_event_name": "AfterTool",
                    "tool_name": "activate_skill", "tool_input": { "name": "zebra-ledger" } }),
            "zebra-ledger",
            "agent",
        ),
        (
            "qwen",
            "skill",
            json!({ "session_id": "s", "hook_event_name": "PostToolUse",
                    "tool_name": "skill", "tool_input": { "skill": "zebra-ledger" } }),
            "zebra-ledger",
            "agent",
        ),
        (
            "qwen",
            "typed",
            json!({ "session_id": "s", "hook_event_name": "UserPromptExpansion",
                    "command_name": "zebra-ledger", "command_args": SECRET,
                    "prompt": format!("/zebra-ledger {SECRET}") }),
            "zebra-ledger",
            "person",
        ),
        (
            "copilot",
            "skill",
            json!({ "sessionId": "s", "toolName": "skill",
                    "toolArgs": { "skill": "zebra-ledger" } }),
            "zebra-ledger",
            "agent",
        ),
        (
            "copilot",
            "skill",
            json!({ "sessionId": "s", "toolName": "skill",
                    "toolArgs": "{\"skill\":\"zebra-ledger\"}" }),
            "zebra-ledger",
            "agent",
        ),
        (
            "opencode",
            "skill",
            json!({ "session_id": "s", "tool_name": "skill",
                    "tool_input": { "name": "zebra-ledger" }, "cwd": "/w" }),
            "zebra-ledger",
            "agent",
        ),
    ]
}

#[test]
fn gemini_qwen_copilot_and_opencode_each_leave_one_line_with_their_agent_and_by() {
    for (client, moment, heard, skill, by) in others() {
        let home = Home::new();
        home.hook_of(client, moment, &heard);

        let lines = home.lines();
        assert_eq!(lines.len(), 1, "{client} {moment} {lines:?}");
        assert_eq!(lines[0]["skill"], skill, "{client} {moment}");
        assert_eq!(lines[0]["by"], by, "{client} {moment}");
        assert_eq!(lines[0]["agent"], client, "{client} {moment}");
        assert!(!home.written().contains(SECRET), "{client} {moment}");
    }
}

#[test]
fn gemini_qwen_copilot_and_opencode_write_nothing_with_skill_use_off() {
    for (client, moment, heard, ..) in others() {
        let home = Home::new();
        home.config("skill_use = false");
        home.hook_of(client, moment, &heard);

        assert!(!home.folder().exists(), "{client} {moment}");
    }
}
