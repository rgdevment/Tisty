use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::{Value, json};
use tisty_core::event::{Op, RecordAdd, StepAdd, TaskAdd};
use tisty_core::model::{RecordKind, RecordStage};
use tisty_core::{Config, Paths, State, Store};
use ulid::Ulid;

use super::said::Client;

pub(super) const REPO: &str = "github.com/owner/repo";
const BRANCH: &str = "feat/x";

/// A home whose agent is let in, one task of the person's and a git folder with an origin.
pub(super) struct World {
    _tmp: tempfile::TempDir,
    pub(super) paths: Paths,
    pub(super) repo: PathBuf,
}

pub(super) fn git(at: &std::path::Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(at)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "tag.gpgsign=false",
        ])
        .args(args)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub(super) fn a_repo(at: &std::path::Path, branch: &str) {
    std::fs::create_dir_all(at).unwrap();
    git(at, &["init", "-q"]);
    git(at, &["checkout", "-q", "-b", branch]);
    git(
        at,
        &[
            "remote",
            "add",
            "origin",
            "https://github.com/owner/repo.git",
        ],
    );
    git(at, &["commit", "-q", "--allow-empty", "-m", "first"]);
}

impl World {
    pub(super) fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
        tisty_core::agent::register(&paths).unwrap();
        let repo = tmp.path().join("repo");
        a_repo(&repo, BRANCH);
        Self {
            _tmp: tmp,
            paths,
            repo,
        }
    }

    fn store(&self) -> Store {
        let config = Config::load_or_init(&self.paths).unwrap();
        let key = tisty_core::signing::mine(&self.paths, &config.device_id);
        Store::open(self.paths.store(), config.device_id)
            .unwrap()
            .signing_with(key)
    }

    fn state(&self) -> State {
        State::replay(&self.store().read_all().unwrap())
    }

    pub(super) fn task(&self, title: &str) -> String {
        let id = Ulid::generate();
        self.store()
            .append(Op::TaskAdd {
                id,
                d: TaskAdd::new(title, "a0"),
            })
            .unwrap();
        id.to_string()
    }

    /// A part of `whole`, with one step still to do.
    pub(super) fn part(&self, whole: &str, title: &str) -> String {
        let id = Ulid::generate();
        let mut d = TaskAdd::new(title, "a0");
        d.part_of = Some(whole.parse().unwrap());
        self.store()
            .append_batch(vec![
                Op::TaskAdd { id, d },
                Op::StepAdd {
                    id,
                    d: StepAdd {
                        step: Ulid::generate(),
                        text: format!("Do {title}"),
                        order: "a0".into(),
                    },
                },
            ])
            .unwrap();
        id.to_string()
    }

    pub(super) fn pr(&self, task: &str, url: Option<&str>, stage: RecordStage) {
        let mut d = RecordAdd::new(Ulid::generate(), RecordKind::Pr, "the pull request", stage);
        d.url = url.map(str::to_string);
        d.repo = Some(REPO.into());
        d.branch = Some(BRANCH.into());
        d.commit = Some("0".repeat(40));
        self.store()
            .append(Op::TaskRecord {
                id: task.parse().unwrap(),
                d,
            })
            .unwrap();
    }

    pub(super) fn hide(&self, task: &str) {
        let id = task.parse().unwrap();
        self.store().append(Op::TaskHide { id }).unwrap();
    }

    pub(super) fn close(&self, task: &str) {
        let id = task.parse().unwrap();
        let ops = self.state().completing(id, jiff::ZonedDateTime::now());
        self.store().append_batch(ops).unwrap();
    }

    pub(super) fn run(
        &self,
        client: Client,
        moment: &str,
        heard: &Value,
        at: i128,
    ) -> Option<String> {
        super::answered(
            &self.paths,
            client,
            moment,
            heard.to_string().as_bytes(),
            at,
        )
    }

    /// The session wrote on the task, so it is the last one it touched.
    pub(super) fn writes_on(&self, client: Client, session: &str, task: &str, at: i128) {
        let tool = match client {
            Client::OpenCode => "tisty_task_note",
            _ => "mcp__tisty__task_note",
        };
        let heard = json!({
            "session_id": session,
            "tool_name": tool,
            "tool_input": { "task": task },
            "cwd": self.repo.display().to_string(),
        });
        assert_eq!(self.run(client, "tool", &heard, at), None);
    }

    /// The session read the task and wrote nothing, so it is the last one it read.
    pub(super) fn reads(&self, client: Client, session: &str, task: &str, at: i128) {
        let heard = json!({
            "session_id": session,
            "tool_name": "mcp__tisty__workspace_read",
            "tool_input": { "task": task },
            "tool_response": "{}",
            "cwd": self.repo.display().to_string(),
        });
        assert_eq!(self.run(client, "tool", &heard, at), None);
    }

    pub(super) fn shell(
        &self,
        client: Client,
        session: &str,
        command: &str,
        out: Option<&str>,
    ) -> Value {
        let tool = match client {
            Client::Devin => "exec",
            Client::OpenCode => "bash",
            _ => "Bash",
        };
        let mut heard = json!({
            "session_id": session,
            "tool_name": tool,
            "tool_input": { "command": command },
            "cwd": self.repo.display().to_string(),
        });
        if let Some(out) = out {
            heard["tool_response"] = json!({ "stdout": out, "stderr": "", "interrupted": false });
        }
        heard
    }

    pub(super) fn stop(&self, client: Client, session: &str, at: i128) -> Option<String> {
        let heard = json!({ "session_id": session, "stop_hook_active": false });
        self.run(client, "stop", &heard, at)
    }
}

pub(super) fn text_of(said: Option<String>) -> String {
    let said = said.unwrap_or_default();
    let Ok(all) = serde_json::from_str::<Value>(&said) else {
        return said;
    };
    [
        &all["hookSpecificOutput"]["additionalContext"],
        &all["context"],
        &all["reason"],
        &all["followup"],
        &all["followup_message"],
    ]
    .iter()
    .find_map(|one| one.as_str())
    .unwrap_or_default()
    .to_string()
}
