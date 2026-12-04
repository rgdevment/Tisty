//! A default build has no relay: with consent left in the config by a build that had it, the hooks collect, send and tell nothing.
#![cfg(not(tisty_flag = "relay"))]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::relay::record::{self, Consent};
use tisty_core::{Config, Paths};

const ORIGIN: &str = "https://github.com/example/relay-test.git";
const NORMALIZED: &str = "github.com/example/relay-test";

struct Machine {
    _base: TempDir,
    data: PathBuf,
    config: PathBuf,
    temp: PathBuf,
    repo: PathBuf,
}

fn git(at: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .current_dir(at)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

impl Machine {
    fn new() -> Self {
        let base = tempfile::tempdir().unwrap();
        let root = base.path().join("a");
        let machine = Self {
            data: base.path().join("shared"),
            config: root.join("config"),
            temp: base.path().join("tmp"),
            repo: root.join("repo"),
            _base: base,
        };
        for one in [&machine.config, &machine.temp, &root.join("gh")] {
            std::fs::create_dir_all(one).unwrap();
        }
        let paths = machine.paths();
        Config::load_or_init(&paths).unwrap();
        tisty_core::agent::register(&paths).unwrap();
        machine
    }

    fn paths(&self) -> Paths {
        Paths::new(&self.data, &self.config)
    }

    fn init_repo(&self) {
        std::fs::create_dir_all(&self.repo).unwrap();
        git(&self.repo, &["init", "-q", "-b", "main"]);
        git(&self.repo, &["remote", "add", "origin", ORIGIN]);
        std::fs::write(self.repo.join("a.txt"), "one").unwrap();
        git(&self.repo, &["add", "."]);
        git(&self.repo, &["commit", "-q", "-m", "first"]);
    }

    fn consent_left_behind(&self) {
        let paths = self.paths();
        let mut config = Config::load_or_init(&paths).unwrap();
        config.relay = Some(Consent {
            since: jiff::Timestamp::now() - jiff::SignedDuration::from_hours(1),
            sends: [NORMALIZED.to_string()].into(),
            left_out: Default::default(),
        });
        config.save(&paths).unwrap();
    }

    fn hook(&self, moment: &str, heard: &Value) -> Output {
        let gh = self.config.parent().unwrap().join("gh");
        let mut child = Command::new(env!("CARGO_BIN_EXE_tisty"))
            .args(["hook", "claude-code", moment])
            .env_remove("LC_ALL")
            .env("TISTY_DATA", &self.data)
            .env("TISTY_CONFIG", &self.config)
            .env("TISTY_CACHE", self.config.join("cache"))
            .env("HOME", &gh)
            .env("USERPROFILE", &gh)
            .env_remove("XDG_CONFIG_HOME")
            .env("TMPDIR", &self.temp)
            .env("TMP", &self.temp)
            .env("TEMP", &self.temp)
            .env("LANG", "en_US.UTF-8")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("DEVIN_PROJECT_DIR")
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
        let out = child.wait_with_output().unwrap();
        assert!(out.status.success(), "{out:?}");
        out
    }

    fn start(&self, session: &str) -> String {
        let out = self.hook(
            "start",
            &json!({ "session_id": session, "cwd": self.repo, "source": "startup" }),
        );
        if out.stdout.is_empty() {
            return String::new();
        }
        let told: Value = serde_json::from_slice(&out.stdout).unwrap();
        told["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn turn(&self, session: &str) {
        self.hook(
            "tool",
            &json!({ "session_id": session, "cwd": self.repo, "tool_name": "Edit",
                     "tool_input": { "file_path": self.repo.join("a.txt") } }),
        );
        self.hook(
            "shell",
            &json!({ "session_id": session, "cwd": self.repo, "tool_name": "Bash",
                     "tool_input": { "command": "git add ." } }),
        );
        self.hook(
            "stop",
            &json!({ "session_id": session, "cwd": self.repo, "stop_hook_active": false }),
        );
    }
}

#[test]
fn compiled_out_with_consent_present_nothing_is_collected_sent_or_told() {
    let machine = Machine::new();
    machine.init_repo();
    machine.consent_left_behind();

    let told = machine.start("s1");
    machine.turn("s1");
    let again = machine.start("s2");
    machine.turn("s2");

    let device = Config::load_or_init(&machine.paths()).unwrap().device_id.0;
    let sent = machine.data.join("store").join(device).join(record::FILE);
    assert!(!sent.exists());
    assert!(!machine.config.join("cache").join("relay").exists());
    for said in [&told, &again] {
        assert!(!said.contains("Git in this folder"), "{said}");
        assert!(!said.contains("any agent on any computer"), "{said}");
        assert!(!said.contains(" left "), "{said}");
    }
}
