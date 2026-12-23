use std::io::Write;
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

const PUBLISHED: &str = "You pushed";

struct Home {
    home: TempDir,
}

impl Home {
    fn new() -> Self {
        let home = Self {
            home: tempfile::tempdir().unwrap(),
        };
        home.person().begins("algo mio");
        home
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.home.path())
    }

    fn cache(&self) -> std::path::PathBuf {
        self.home.path().join("cache")
    }

    fn turn_hooks_off(&self) {
        let config = self.home.path().join("config").join("config.toml");
        let kept = std::fs::read_to_string(&config).unwrap();
        std::fs::write(&config, format!("turn_hooks = false\n{kept}")).unwrap();
    }

    fn hook(&self, client: &str, moment: &str, heard: &Value) -> Output {
        let root = self.home.path();
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .args(["hook", client, moment])
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"))
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn ran(&self, client: &str) -> Option<i128> {
        let file = self.cache().join("hooks-ran").join(client);
        std::fs::read_to_string(file).ok()?.trim().parse().ok()
    }
}

fn said(out: &Output) -> String {
    assert!(out.status.success(), "{out:?}");
    String::from_utf8_lossy(&out.stdout).to_string()
}

fn stopped(home: &Home, client: &str, session: &Value) -> String {
    said(&home.hook(client, "stop", session))
}

fn in_session(session: &str) -> Value {
    json!({ "session_id": session, "stop_hook_active": false })
}

fn shell_push(session: &str) -> Value {
    json!({ "session_id": session, "tool_name": "Bash",
            "tool_input": { "command": "git push" } })
}

fn writes_in_tisty(home: &Home, client: &str, session: &str) {
    let task = home.person().id_of("algo mio").to_string();
    let heard = json!({ "session_id": session, "tool_name": "mcp__tisty__task_note",
                        "tool_input": { "task": task } });
    assert_eq!(said(&home.hook(client, "tool", &heard)), "");
}

fn starting(session: &str) -> Value {
    json!({ "session_id": session, "source": "startup" })
}

fn a_checkout(home: &Home) -> String {
    let at = home.home.path().join("checkout");
    if !at.exists() {
        std::fs::create_dir_all(&at).unwrap();
        for args in [
            vec!["init", "-q"],
            vec!["checkout", "-q", "-b", "feat/x"],
            vec![
                "remote",
                "add",
                "origin",
                "https://github.com/owner/repo.git",
            ],
            vec![
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@t",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "first",
            ],
        ] {
            let out = Command::new("git")
                .arg("-C")
                .arg(&at)
                .args(&args)
                .output()
                .unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
        }
    }
    at.display().to_string()
}

fn pushed(home: &Home, client: &str, session: &str) -> String {
    let mut heard = shell_push(session);
    heard["cwd"] = json!(a_checkout(home));
    said(&home.hook(client, "shell", &heard))
}

#[test]
fn claude_code_is_asked_after_the_first_push_of_a_turn_and_not_after_the_second_nor_at_the_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    writes_in_tisty(&home, "claude-code", "s-two");

    assert!(pushed(&home, "claude-code", "s-two").contains(PUBLISHED));
    assert_eq!(pushed(&home, "claude-code", "s-two"), "");
    assert_eq!(stopped(&home, "claude-code", &in_session("s-two")), "");
}

#[test]
fn claude_code_is_asked_again_after_a_push_in_the_next_turn() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    writes_in_tisty(&home, "claude-code", "s-next");

    assert!(pushed(&home, "claude-code", "s-next").contains(PUBLISHED));
    assert_eq!(stopped(&home, "claude-code", &in_session("s-next")), "");
    assert!(pushed(&home, "claude-code", "s-next").contains(PUBLISHED));
    assert_eq!(pushed(&home, "claude-code", "s-next"), "");
}

#[test]
fn codex_with_two_pushes_is_asked_once_at_the_stop_and_not_at_a_second_stop() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    writes_in_tisty(&home, "codex", "s-codex");

    assert_eq!(pushed(&home, "codex", "s-codex"), "");
    assert_eq!(pushed(&home, "codex", "s-codex"), "");
    assert!(stopped(&home, "codex", &in_session("s-codex")).contains(PUBLISHED));
    assert_eq!(stopped(&home, "codex", &in_session("s-codex")), "");
}

#[test]
fn a_start_writes_when_it_ran_for_claude_code_and_for_codex_in_nanoseconds() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let before = jiff::Timestamp::now().as_nanosecond();

    for client in ["claude-code", "codex"] {
        home.hook(client, "start", &starting("s-ran"));
        let at = home.ran(client).unwrap();
        assert!(at >= before, "{client}: {at} < {before}");
        assert!(at <= jiff::Timestamp::now().as_nanosecond(), "{client}");
        assert!(at > 1_000_000_000_000_000_000, "{client}: {at}");
    }
}

#[test]
fn a_second_start_updates_when_it_ran() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    home.hook("claude-code", "start", &starting("s-again"));
    let first = home.ran("claude-code").unwrap();
    home.hook("claude-code", "start", &starting("s-again"));
    let second = home.ran("claude-code").unwrap();

    assert!(second > first, "{second} <= {first}");
}

#[test]
fn a_start_is_recorded_even_with_the_door_closed() {
    let home = Home::new();

    home.hook("claude-code", "start", &starting("s-closed"));

    assert!(home.ran("claude-code").is_some());
}

#[test]
fn a_start_is_recorded_even_with_turn_hooks_off() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    home.turn_hooks_off();

    let out = home.hook("claude-code", "start", &starting("s-off"));

    assert!(said(&out).is_empty());
    assert!(home.ran("claude-code").is_some());
}

#[test]
fn a_start_without_a_session_id_is_recorded() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    home.hook("claude-code", "start", &json!({ "source": "startup" }));

    assert!(home.ran("claude-code").is_some());
}

#[test]
fn the_other_moments_do_not_record_anything() {
    let home = Home::new();
    home.person().lets_the_agent_in();
    let tool = json!({ "session_id": "s-other", "tool_name": "Read",
                       "tool_input": { "file_path": "a.txt" } });

    home.hook("claude-code", "shell", &shell_push("s-other"));
    home.hook("claude-code", "stop", &in_session("s-other"));
    home.hook("claude-code", "tool", &tool);
    home.hook("claude-code", "before", &tool);

    assert!(home.ran("claude-code").is_none());
    assert!(!home.cache().join("hooks-ran").exists());
}

#[test]
fn a_client_name_that_is_not_known_records_nothing() {
    let home = Home::new();
    home.person().lets_the_agent_in();

    home.hook("not-a-client", "start", &starting("s-unknown"));
    home.hook("../x", "start", &starting("s-unknown"));

    assert!(!home.cache().join("hooks-ran").exists());
    assert!(home.ran("not-a-client").is_none());
}
