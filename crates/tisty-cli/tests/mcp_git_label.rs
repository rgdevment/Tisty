use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};
use tempfile::TempDir;

mod person;

const REPO: &str = "github.com/o/r";
// Git is read within 400 ms: one test at a time keeps a busy machine from reading as "not checked".
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn alone() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME
        .lock()
        .unwrap_or_else(|held| held.into_inner())
}

const URL: &str = "https://github.com/o/r/pull/9";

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

    fn cache(&self) -> PathBuf {
        self.home.path().join("cache")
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

    fn log_of(&self, task: &str) -> Vec<String> {
        self.person().state().tasks[&person::task(task)]
            .log
            .iter()
            .map(|one| one.body.clone())
            .collect()
    }

    fn resolved(&self, task: &str) -> bool {
        self.person().state().tasks[&person::task(task)]
            .resolved
            .is_some()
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

    fn done(&mut self, task: &str, why: Option<&str>) -> Value {
        let mut args = json!({ "outcome": "done", "task": task, "body": "Done." });
        if let Some(why) = why {
            args["why"] = json!(why);
        }
        self.answer("task_resolve", args)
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

fn texted(said: &Value) -> &str {
    said["content"][0]["text"].as_str().unwrap()
}

fn git_in(at: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .env(
            "GIT_CONFIG_GLOBAL",
            std::env::temp_dir().join("tisty-test-no-global-gitconfig"),
        )
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

// Reads say `github.com/o/r`; pushes go to a bare repo in the temp folder, so nothing leaves the machine.
struct Clone {
    _tmp: TempDir,
    work: PathBuf,
}

impl Clone {
    fn new() -> Self {
        let tmp = tempfile::tempdir().unwrap();
        let origin = tmp.path().join("origin.git");
        let work = tmp.path().join("work");
        std::fs::create_dir_all(&origin).unwrap();
        std::fs::create_dir_all(&work).unwrap();
        git_in(&origin, &["init", "-q", "--bare", "-b", "main"]);
        git_in(&work, &["init", "-q", "-b", "main"]);
        git_in(
            &work,
            &["remote", "add", "origin", "https://github.com/o/r.git"],
        );
        git_in(
            &work,
            &["config", "remote.origin.pushurl", origin.to_str().unwrap()],
        );
        let me = Self { _tmp: tmp, work };
        me.commit("a.txt", "first");
        me.git(&["push", "-q", "-u", "origin", "main"]);
        me
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(&self.work, args)
    }

    fn commit(&self, file: &str, subject: &str) {
        std::fs::write(self.work.join(file), format!("{subject}\n")).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    fn feature_with_two_commits_not_pushed(&self) {
        self.git(&["switch", "-q", "-c", "feat/x"]);
        self.commit("b.txt", "add b");
        self.commit("c.txt", "add c");
    }

    fn push_feature(&self) {
        self.git(&["push", "-q", "-u", "origin", "feat/x"]);
    }

    fn known_by(&self, served: &Served) {
        tisty_core::local_git::remember(&served.cache(), REPO, &self.work).unwrap();
        assert_eq!(
            tisty_core::local_git::found(&served.cache(), REPO).as_deref(),
            Some(self.work.as_path()),
            "the folder must read back as the repo it is"
        );
    }
}

fn finished(talk: &mut Connection) -> String {
    let said = talk.call(
        "task_create",
        json!({ "for": "agent", "title": "Export the data", "steps": ["Write it"], "list": "Work" }),
    );
    let task = shown(&said)["id"].as_str().unwrap().to_string();
    talk.call(
        "task_edit_steps",
        json!({ "action": "tick", "task": task, "step": "Write it" }),
    );
    task
}

fn files_the_pr(talk: &mut Connection, task: &str) -> Value {
    talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nCI is green",
                "record": { "kind": "pr", "stage": "open", "url": URL, "repo": REPO, "branch": "feat/x" } }),
    )
}

#[test]
fn fix_and_close_a_done_over_unpushed_commits_is_refused_then_accepted_once_pushed() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let written = served.log_of(&task).len();

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(refused.contains("is not said done yet"), "{refused}");
    assert!(
        refused.contains("branch \"feat/x\"") || refused.contains("PR \"Export the data\""),
        "{refused}"
    );
    assert!(refused.contains("2 commit(s) not pushed"), "{refused}");
    assert!(refused.contains("Nothing was said."), "{refused}");
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written, "nothing was written");

    git.push_feature();
    let said = talk.done(&task, None);
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
    assert_eq!(shown(&said)["git"][0]["said"], "pushed", "{said}");
    assert!(texted(&said).contains("Git labels read"), "{said}");
    assert!(texted(&said).contains("; git: pushed"), "{said}");
}

#[test]
fn close_with_why_the_first_done_is_refused_even_with_why_and_the_second_is_accepted() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let why = "closed hours: published when the window opens";
    let written = served.log_of(&task).len();

    let refused = talk.done(&task, Some(why));
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(
        texted(&refused).contains("2 commit(s) not pushed"),
        "{refused}"
    );
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written);

    let said = talk.done(&task, Some(why));
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
    assert!(
        texted(&said).contains("Your `why` is on the proof"),
        "{said}"
    );
    let proof = served.log_of(&task).last().cloned().unwrap();
    assert!(proof.starts_with("Done."), "{proof}");
    assert!(
        proof.contains("Left as git on this computer, as of its last `git fetch` shows it"),
        "{proof}"
    );
    assert!(proof.contains("2 commit(s) not pushed"), "{proof}");
    assert!(proof.contains(why), "{proof}");
    assert_eq!(shown(&said)["git"][0]["said"], "not_pushed");
}

#[test]
fn repeating_done_without_why_is_refused_every_time() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);
    let written = served.log_of(&task).len();

    for _ in 0..3 {
        let refused = talk.refused(
            "task_resolve",
            json!({ "outcome": "done", "task": task, "body": "Done." }),
        );
        assert!(refused.contains("2 commit(s) not pushed"), "{refused}");
    }
    assert!(!served.resolved(&task));
    assert_eq!(served.log_of(&task).len(), written);

    let said = talk.done(&task, Some("not part of this task"));
    assert_ne!(said["isError"], true, "{said}");
    assert!(served.resolved(&task));
}

#[test]
fn an_uncommitted_worktree_holds_the_first_done_too() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    std::fs::write(git.work.join("loose.txt"), "not committed\n").unwrap();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);

    let refused = talk.refused(
        "task_resolve",
        json!({ "outcome": "done", "task": task, "body": "Done." }),
    );
    assert!(
        refused.contains("uncommitted changes in the worktree"),
        "{refused}"
    );
    assert!(!served.resolved(&task));
}

#[test]
fn a_pushed_branch_never_warns_and_a_why_with_nothing_open_is_not_written() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.push_feature();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    files_the_pr(&mut talk, &task);

    let said = talk.done(&task, Some("nothing to explain"));
    assert_ne!(said["isError"], true, "{said}");
    assert_eq!(shown(&said)["git"][0]["said"], "pushed");
    assert!(!texted(&said).contains("Your `why`"), "{said}");
    let proof = served.log_of(&task).last().cloned().unwrap();
    assert!(!proof.contains("Left as"), "{proof}");
}

#[test]
fn a_repo_with_no_known_folder_gets_no_label_and_never_warns() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = files_the_pr(&mut talk, &task);
    assert!(shown(&filed).get("git").is_none(), "{filed}");
    assert!(!texted(&filed).contains("Git:"), "{filed}");

    let said = talk.done(&task, None);
    assert_ne!(said["isError"], true, "{said}");
    assert!(shown(&said).get("git").is_none(), "{said}");
    assert!(!texted(&said).contains("Git labels"), "{said}");
    assert!(served.resolved(&task));
}

#[test]
fn filing_a_pr_record_answers_with_its_git_label_and_the_git_key() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let filed = files_the_pr(&mut talk, &task);

    let text = texted(&filed);
    assert!(
        text.contains("Git: on this computer: 2 commit(s) not pushed (git on this computer, as of its last `git fetch`)."),
        "{text}"
    );
    assert_eq!(shown(&filed)["git"]["said"], "not_pushed");
    assert_eq!(shown(&filed)["git"]["commits"], 2);
    assert!(
        shown(&filed)["said"]
            .as_str()
            .unwrap()
            .contains("Git: on this computer"),
        "{filed}"
    );
}

#[test]
fn a_record_that_is_not_an_open_pr_gets_no_git_label() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);

    let issue = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Cut uploads at night",
                "record": { "kind": "issue", "stage": "open", "url": "https://github.com/o/r/issues/3" } }),
    );
    assert!(shown(&issue).get("git").is_none(), "{issue}");
    assert!(!texted(&issue).contains("Git:"), "{issue}");

    let merged = talk.call(
        "task_note",
        json!({ "action": "add", "task": task, "body": "Export the data\nLanded",
                "record": { "kind": "pr", "stage": "merged", "url": URL, "repo": REPO, "branch": "feat/x" } }),
    );
    assert!(shown(&merged).get("git").is_none(), "{merged}");
}

#[test]
fn the_task_index_and_a_record_read_carry_the_git_label() {
    let _alone = alone();
    let served = Served::new();
    let git = Clone::new();
    git.feature_with_two_commits_not_pushed();
    git.known_by(&served);
    let mut talk = served.connect();
    let task = finished(&mut talk);
    let filed = files_the_pr(&mut talk, &task);
    let record = shown(&filed)["record"].as_str().unwrap().to_string();

    let read = talk.call("workspace_read", json!({ "task": task }));
    let text = texted(&read);
    assert!(
        text.contains(" — git: on this computer: 2 commit(s) not pushed"),
        "{text}"
    );
    assert!(
        text.contains("(Git labels read git on this computer, as of its last `git fetch`.)"),
        "{text}"
    );

    let one = talk.call("workspace_read", json!({ "task": task, "ref": record }));
    let text = texted(&one);
    assert!(
        text.contains("git: on this computer: 2 commit(s) not pushed"),
        "{text}"
    );
    assert!(text.contains("as of its last `git fetch`"), "{text}");
}

#[test]
fn why_belongs_to_done_only() {
    let served = Served::new();
    let mut talk = served.connect();
    let task = finished(&mut talk);

    for outcome in ["not_doing", "reopen"] {
        let refused = talk.refused(
            "task_resolve",
            json!({ "outcome": outcome, "task": task, "body": "Nope.", "why": "because" }),
        );
        assert!(
            refused.contains("`why` apply only to `outcome: \"done\"`"),
            "{refused}"
        );
    }
    assert!(!served.resolved(&task));
}
