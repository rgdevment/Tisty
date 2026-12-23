#![cfg(windows)]

use std::io::{Read, Write};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

use crate::person;

struct Bare {
    store: TempDir,
    profile: TempDir,
}

impl Bare {
    fn new() -> Self {
        let bare = Self {
            store: tempfile::tempdir().unwrap(),
            profile: tempfile::tempdir().unwrap(),
        };
        bare.person().begins("algo mio");
        bare
    }

    fn person(&self) -> person::Person {
        person::Person::at(self.store.path())
    }

    fn tisty(&self, args: &[&str]) -> Command {
        let root = self.store.path();
        let mut tisty = self.without_folders(args);
        tisty
            .env("TISTY_DATA", root.join("data"))
            .env("TISTY_CONFIG", root.join("config"))
            .env("TISTY_CACHE", root.join("cache"));
        tisty
    }

    fn without_folders(&self, args: &[&str]) -> Command {
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty
            .args(args)
            .env("LANG", "en_US.UTF-8")
            .env_remove("LC_ALL")
            .env_remove("TISTY_DATA")
            .env_remove("TISTY_CONFIG")
            .env_remove("TISTY_CACHE")
            .env_remove("TISTY_PROFILE")
            .env("USERPROFILE", self.profile.path())
            .env("HOME", self.profile.path())
            .env_remove("APPDATA")
            .env_remove("LOCALAPPDATA")
            .env("TZ", "America/Santiago")
            .env_remove("DEVIN_PROJECT_DIR")
            .env_remove("CLAUDE_PROJECT_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        tisty
    }

    fn silenced(&self, mut command: Command) -> Output {
        let mut child = command.spawn().unwrap();
        child.stdin.take().unwrap().write_all(b"not json").unwrap();
        child.wait_with_output().unwrap()
    }

    fn profile_is_empty(&self) -> bool {
        std::fs::read_dir(self.profile.path())
            .unwrap()
            .next()
            .is_none()
    }

    fn hook(&self, moment: &str, heard: &Value) -> Output {
        let mut child = self
            .tisty(&["hook", "claude-code", moment])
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
}

#[test]
fn the_door_opens_with_every_folder_told_and_a_profile_without_appdata() {
    let bare = Bare::new();
    let greeted = json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": { "name": "claude-code", "version": "1" } },
    });
    let mut child = bare.tisty(&["mcp"]).spawn().unwrap();
    let mut pipe = child.stdin.take().unwrap();
    writeln!(pipe, "{greeted}").unwrap();
    let mut out = child.stdout.take().unwrap();
    let mut heard = [0u8; 1];
    out.read_exact(&mut heard).unwrap();
    drop(pipe);
    let finished = child.wait_with_output().unwrap();

    let stderr = String::from_utf8_lossy(&finished.stderr);
    assert!(
        !stderr.contains("could not determine the home directory"),
        "{stderr}"
    );
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(heard[0], b'{');
    assert!(bare.store.path().join("config").is_dir());
    assert!(bare.store.path().join("data").is_dir());
    assert!(bare.profile_is_empty());
}

#[test]
fn a_turn_hook_does_its_work_with_every_folder_told_and_a_profile_without_appdata() {
    let bare = Bare::new();
    bare.person().lets_the_agent_in();
    let edit = json!({ "session_id": "s-bare", "tool_name": "Write" });
    let stop = json!({ "session_id": "s-bare", "stop_hook_active": false });

    let tool = bare.hook("tool", &edit);
    let stopped = bare.hook("stop", &stop);

    assert!(tool.status.success(), "{tool:?}");
    assert!(stopped.status.success(), "{stopped:?}");
    let stderr = String::from_utf8_lossy(&stopped.stderr);
    assert!(
        !stderr.contains("could not determine the home directory"),
        "{stderr}"
    );
    let handed: Value = serde_json::from_slice(&stopped.stdout).expect(&stderr);
    assert_eq!(handed["decision"], "block");
    assert!(
        handed["reason"]
            .as_str()
            .unwrap()
            .contains("You edited files this turn and wrote nothing in Tisty"),
        "{handed}"
    );
    assert!(bare.store.path().join("cache").is_dir());
    assert!(bare.profile_is_empty());
}

#[test]
fn a_hook_without_folders_or_appdata_says_it_did_not_run() {
    let bare = Bare::new();

    let said = bare.silenced(bare.without_folders(&["hook", "claude-code", "before"]));

    assert!(said.status.success(), "{said:?}");
    assert!(said.stdout.is_empty(), "{said:?}");
    assert_eq!(
        String::from_utf8_lossy(&said.stderr),
        "Tisty: the hook could not find this account's home folder, so it did not run.\n"
    );
    assert!(bare.profile_is_empty());
}

#[test]
fn a_run_hook_without_folders_or_appdata_says_it_did_not_run() {
    let bare = Bare::new();

    let said = bare.silenced(bare.without_folders(&[
        "run-hook",
        "--name",
        "nothing-here.ps1",
        "--agent",
        "claude-code",
    ]));

    assert!(said.status.success(), "{said:?}");
    assert!(said.stdout.is_empty(), "{said:?}");
    assert_eq!(
        String::from_utf8_lossy(&said.stderr),
        "Tisty: the hook nothing-here.ps1 could not find this account's home folder, so it did not run.\n"
    );
    assert!(bare.profile_is_empty());
}
