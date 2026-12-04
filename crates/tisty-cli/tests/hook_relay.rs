#![cfg_attr(not(feature = "relay"), allow(dead_code, unused_imports))]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use tempfile::TempDir;
use tisty_core::relay::record::{self, Consent};
use tisty_core::{Config, DeviceId, Op, Paths, Store};

const ORIGIN: &str = "https://github.com/example/relay-test.git";
const NORMALIZED: &str = "github.com/example/relay-test";

struct World {
    base: TempDir,
}

struct Machine {
    data: PathBuf,
    config: PathBuf,
    temp: PathBuf,
    repo: PathBuf,
    no_git: std::cell::Cell<bool>,
}

impl World {
    fn new() -> Self {
        Self {
            base: tempfile::tempdir().unwrap(),
        }
    }

    fn machine(&self, name: &str) -> Machine {
        let root = self.base.path().join(name);
        let temp = self.base.path().join("tmp");
        std::fs::create_dir_all(&temp).unwrap();
        let machine = Machine {
            data: self.base.path().join("shared"),
            config: root.join("config"),
            temp,
            repo: root.join("repo"),
            no_git: std::cell::Cell::new(false),
        };
        std::fs::create_dir_all(&machine.config).unwrap();
        std::fs::create_dir_all(root.join("gh")).unwrap();
        let paths = machine.paths();
        Config::load_or_init(&paths).unwrap();
        tisty_core::agent::register(&paths).unwrap();
        machine
    }
}

fn git(at: &Path, args: &[&str]) -> String {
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
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

impl Machine {
    fn paths(&self) -> Paths {
        Paths::new(&self.data, &self.config)
    }

    fn device(&self) -> String {
        Config::load_or_init(&self.paths()).unwrap().device_id.0
    }

    fn init_repo(&self, origin: &str) {
        std::fs::create_dir_all(&self.repo).unwrap();
        git(&self.repo, &["init", "-q", "-b", "main"]);
        git(&self.repo, &["remote", "add", "origin", origin]);
        std::fs::write(self.repo.join("a.txt"), "one").unwrap();
        git(&self.repo, &["add", "."]);
        git(&self.repo, &["commit", "-q", "-m", "first"]);
    }

    fn clone_from(&self, other: &Machine) {
        let out = Command::new("git")
            .args(["clone", "-q"])
            .arg(&other.repo)
            .arg(&self.repo)
            .output()
            .unwrap();
        assert!(out.status.success(), "{out:?}");
        git(&self.repo, &["remote", "set-url", "origin", ORIGIN]);
    }

    fn enable(&self, sends: &[&str]) {
        let paths = self.paths();
        let mut config = Config::load_or_init(&paths).unwrap();
        let mut consent = Consent::new(Timestamp::now() - SignedDuration::from_hours(1));
        consent.sends = sends.iter().map(|one| one.to_string()).collect();
        config.relay = Some(consent);
        config.save(&paths).unwrap();
    }

    fn disable(&self) {
        let paths = self.paths();
        let mut config = Config::load_or_init(&paths).unwrap();
        config.relay = None;
        config.save(&paths).unwrap();
    }

    fn path(&self) -> std::ffi::OsString {
        if self.no_git.get() {
            return self.temp.clone().into_os_string();
        }
        std::env::var_os("PATH").unwrap_or_default()
    }

    fn hook(&self, moment: &str, heard: &Value) -> Output {
        let mut tisty = Command::new(env!("CARGO_BIN_EXE_tisty"));
        tisty
            .args(["hook", "claude-code", moment])
            .env_remove("LC_ALL")
            .env("TISTY_DATA", &self.data)
            .env("TISTY_CONFIG", &self.config)
            .env("TISTY_CACHE", self.config.join("cache"))
            .env("HOME", self.config.parent().unwrap().join("gh"))
            .env("USERPROFILE", self.config.parent().unwrap().join("gh"))
            .env_remove("XDG_CONFIG_HOME")
            .env("PATH", self.path())
            .env("TMPDIR", &self.temp)
            .env("TMP", &self.temp)
            .env("TEMP", &self.temp)
            .env("TZ", "America/Santiago")
            .env("LANG", "en_US.UTF-8")
            .env_remove("CLAUDE_PROJECT_DIR")
            .env_remove("DEVIN_PROJECT_DIR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = tisty.spawn().unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(heard.to_string().as_bytes())
            .unwrap();
        child.wait_with_output().unwrap()
    }

    fn start(&self, session: &str, cwd: &Path) -> String {
        let out = self.hook(
            "start",
            &json!({ "session_id": session, "cwd": cwd, "source": "startup" }),
        );
        assert!(out.status.success(), "{out:?}");
        if out.stdout.is_empty() {
            return String::new();
        }
        let told: Value = serde_json::from_slice(&out.stdout).unwrap();
        told["hookSpecificOutput"]["additionalContext"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    }

    fn edit(&self, session: &str, cwd: &Path, file: &Path) {
        let out = self.hook(
            "tool",
            &json!({ "session_id": session, "cwd": cwd, "tool_name": "Edit",
                     "tool_input": { "file_path": file } }),
        );
        assert!(out.status.success(), "{out:?}");
    }

    fn shell(&self, session: &str, cwd: &Path, command: &str) {
        let out = self.hook(
            "shell",
            &json!({ "session_id": session, "cwd": cwd, "tool_name": "Bash",
                     "tool_input": { "command": command } }),
        );
        assert!(out.status.success(), "{out:?}");
    }

    fn stop(&self, session: &str, cwd: &Path) {
        let out = self.hook(
            "stop",
            &json!({ "session_id": session, "cwd": cwd, "stop_hook_active": false }),
        );
        assert!(out.status.success(), "{out:?}");
    }

    fn traveller(&self) -> PathBuf {
        self.data
            .join("store")
            .join(self.device())
            .join(record::FILE)
    }

    fn traveller_text(&self) -> Option<String> {
        std::fs::read_to_string(self.traveller()).ok()
    }

    fn rows(&self) -> Vec<Value> {
        let said: Value = serde_json::from_str(&self.traveller_text().unwrap()).unwrap();
        said["rows"].as_array().cloned().unwrap_or_default()
    }

    fn locals(&self) -> usize {
        std::fs::read_dir(self.config.join("cache").join("relay"))
            .map(|found| found.count())
            .unwrap_or(0)
    }
}

fn relay_lines(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|one| one.contains(" left ") || one.starts_with("Here: "))
        .collect()
}

fn assert_private(text: &str, extra: &[&Path]) {
    let said: Value = serde_json::from_str(text).unwrap();
    let mut bare = text.to_string();
    for row in said["rows"].as_array().cloned().unwrap_or_default() {
        if let Some(branch) = row["branch"].as_str() {
            bare = bare.replace(branch, "");
        }
    }
    for leak in [
        "relay-test",
        "example",
        "github",
        "http",
        "://",
        "@",
        "\\",
        "/",
    ] {
        assert!(!bare.contains(leak), "{leak:?} in {text}");
    }
    for drive in ('A'..='Z').map(|one| format!("{one}:")) {
        assert!(!bare.contains(&drive), "{drive} in {text}");
    }
    for path in extra {
        let said = path.to_string_lossy();
        assert!(!text.contains(said.as_ref()), "{said} in {text}");
    }
}

fn head(at: &Path) -> String {
    git(at, &["rev-parse", "--short=7", "HEAD"])
}

#[test]
fn with_the_relay_off_nothing_is_written_anywhere() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.start("s1", &a.repo);
    a.edit("s1", &a.repo, &a.repo.join("a.txt"));
    a.shell("s1", &a.repo, "git add .");
    a.stop("s1", &a.repo);
    assert_eq!(a.locals(), 0);
    assert!(a.traveller_text().is_none());
    assert!(!a.config.join("cache").join("relay").exists());
}

#[cfg(not(feature = "relay"))]
#[test]
fn compiled_out_with_consent_present_nothing_is_collected_or_told() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    let told = a.start("s1", &a.repo);
    a.edit("s1", &a.repo, &a.repo.join("a.txt"));
    a.shell("s1", &a.repo, "git add .");
    a.stop("s1", &a.repo);
    let again = a.start("s2", &a.repo);
    a.stop("s2", &a.repo);

    assert_eq!(a.locals(), 0);
    assert!(a.traveller_text().is_none());
    assert!(!a.config.join("cache").join("relay").exists());
    for said in [&told, &again] {
        assert!(!said.contains("Git in this folder"), "{said}");
        assert!(!said.contains("any agent on any computer"), "{said}");
        assert!(relay_lines(said).is_empty(), "{said}");
    }
}

#[cfg(feature = "relay")]
#[test]
fn switched_on_without_sending_the_repo_a_local_record_is_kept_but_nothing_travels() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[]);
    a.start("s1", &a.repo);
    a.stop("s1", &a.repo);
    assert_eq!(a.locals(), 1);
    assert!(a.traveller_text().is_none_or(|_| a.rows().is_empty()));
}

#[cfg(feature = "relay")]
#[test]
fn sending_the_repo_puts_one_correct_row_in_the_travelling_file() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    a.start("s1", &a.repo);
    std::fs::write(a.repo.join("new.txt"), "x").unwrap();
    a.stop("s1", &a.repo);

    let rows = a.rows();
    assert_eq!(rows.len(), 1, "{:?}", a.traveller_text());
    let row = &rows[0];
    assert_eq!(row["branch"], "main");
    assert_eq!(row["commit"], head(&a.repo));
    assert_eq!(row["uncommitted"], 1);
    assert_eq!(row["ahead"], 0);
    assert_eq!(row["upstream"], "none");
    assert_eq!(row["client"], "claude-code");
    let store = tisty_core::store::peek_identity(a.paths().store()).unwrap();
    assert_eq!(
        row["repo"].as_str().map(str::to_string),
        record::key(&store, NORMALIZED)
    );
    assert_private(&a.traveller_text().unwrap(), &[&a.repo]);
}

#[cfg(feature = "relay")]
#[test]
fn an_edit_updates_the_file_at_most_once_a_minute_and_a_stop_always_looks() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    a.start("s1", &a.repo);
    std::fs::write(a.repo.join("one.txt"), "1").unwrap();
    a.edit("s1", &a.repo, &a.repo.join("one.txt"));
    let first = a.rows()[0]["uncommitted"].clone();
    std::fs::write(a.repo.join("two.txt"), "2").unwrap();
    a.edit("s1", &a.repo, &a.repo.join("two.txt"));
    assert_eq!(a.rows()[0]["uncommitted"], first);
    a.stop("s1", &a.repo);
    assert_eq!(a.rows()[0]["uncommitted"], 2);
}

#[cfg(feature = "relay")]
#[test]
fn a_command_that_moves_git_is_looked_at_and_one_that_does_not_is_not() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    a.start("s1", &a.repo);
    let before = head(&a.repo);
    assert_eq!(a.rows()[0]["commit"], before);
    std::fs::write(a.repo.join("b.txt"), "b").unwrap();
    git(&a.repo, &["add", "."]);
    git(&a.repo, &["commit", "-q", "-m", "second"]);
    a.shell("s1", &a.repo, "ls -la");
    assert_eq!(a.rows()[0]["commit"], before);
    a.shell("s1", &a.repo, "git commit -m second");
    assert_eq!(a.rows()[0]["commit"], head(&a.repo));
    assert_ne!(head(&a.repo), before);
}

#[cfg(feature = "relay")]
#[test]
fn a_session_opened_outside_the_repo_that_edits_a_file_inside_is_told_of_that_repo() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    let outside = world.base.path().join("a").join("elsewhere");
    std::fs::create_dir_all(&outside).unwrap();
    a.edit("s1", &outside, &a.repo.join("a.txt"));
    a.stop("s1", &outside);
    let rows = a.rows();
    assert_eq!(rows.len(), 1, "{:?}", a.traveller_text());
    assert_eq!(rows[0]["branch"], "main");
    assert_private(&a.traveller_text().unwrap(), &[&a.repo, &outside]);
}

#[cfg(feature = "relay")]
#[test]
fn two_sessions_at_once_on_two_branches_both_show() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    a.enable(&[NORMALIZED]);
    let second = world.base.path().join("a").join("second");
    git(
        &a.repo,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feat/other",
            second.to_str().unwrap(),
        ],
    );
    a.start("s1", &a.repo);
    a.start("s2", &second);
    a.stop("s2", &second);
    a.stop("s1", &a.repo);
    let mut branches: Vec<String> = a
        .rows()
        .iter()
        .map(|row| row["branch"].as_str().unwrap().to_string())
        .collect();
    branches.sort();
    assert_eq!(branches, ["feat/other", "main"], "{:?}", a.traveller_text());
    assert_private(&a.traveller_text().unwrap(), &[&a.repo, &second]);
}

#[cfg(feature = "relay")]
#[test]
fn an_insteadof_in_the_global_git_config_still_names_the_same_repo() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo("gh:relay-test.git");
    std::fs::write(
        world.base.path().join("a").join("gh").join(".gitconfig"),
        "[url \"https://github.com/example/\"]\n\tinsteadOf = gh:\n",
    )
    .unwrap();
    a.enable(&[NORMALIZED]);
    a.start("s1", &a.repo);
    a.stop("s1", &a.repo);
    assert_eq!(a.rows().len(), 1, "{:?}", a.traveller_text());
}

#[cfg(feature = "relay")]
#[test]
fn a_repo_whose_origin_is_a_local_path_never_travels() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo("C:\\somewhere\\repo.git");
    a.enable(&[NORMALIZED]);
    a.start("s1", &a.repo);
    a.stop("s1", &a.repo);
    assert!(a.traveller_text().is_none());
}

#[cfg(feature = "relay")]
#[test]
fn the_start_of_another_computer_says_what_the_first_left_and_what_this_one_has() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    std::fs::write(a.repo.join("dirty.txt"), "x").unwrap();
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);

    let said = b.start("sb", &b.repo);
    let lines = relay_lines(&said);
    assert_eq!(lines.len(), 2, "{said}");
    assert!(lines[0].starts_with("On another computer at "), "{said}");
    assert!(lines[0].contains("Claude Code left main at "), "{said}");
    assert!(lines[0].contains(&head(&a.repo)), "{said}");
    assert!(lines[0].contains("1 file uncommitted"), "{said}");
    assert!(lines[0].contains("no upstream set"), "{said}");
    assert_eq!(lines[1], "Here: the same branch and commit.");
    assert!(!said.contains(a.repo.to_string_lossy().as_ref()), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn a_computer_that_lacks_the_commit_is_told_so() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    std::fs::write(a.repo.join("more.txt"), "m").unwrap();
    git(&a.repo, &["add", "."]);
    git(&a.repo, &["commit", "-q", "-m", "ahead of b"]);
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    let said = b.start("sb", &b.repo);
    let lines = relay_lines(&said);
    assert_eq!(lines.len(), 2, "{said}");
    assert_eq!(
        lines[1],
        format!("Here: this computer does not have {}.", head(&a.repo))
    );
}

#[cfg(feature = "relay")]
#[test]
fn with_this_computers_switch_off_the_start_says_nothing_of_the_other() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);
    b.disable();
    let said = b.start("sb", &b.repo);
    assert!(relay_lines(&said).is_empty(), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn a_repo_that_is_not_sent_by_the_other_computer_is_not_told() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);
    let said = b.start("sb", &b.repo);
    assert!(relay_lines(&said).is_empty(), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn turning_it_off_leaves_a_tombstone_and_the_other_computer_stops_hearing() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    assert_eq!(relay_lines(&b.start("sb", &b.repo)).len(), 2);

    let paths = a.paths();
    let device = a.device();
    let state = tisty_core::Config::load_or_init(&paths).unwrap();
    assert!(state.relay.is_some());
    a.disable();
    record::upkeep(
        &paths,
        None,
        &device,
        Timestamp::now(),
        record::Pace::Person,
    );

    let text = a.traveller_text().unwrap();
    let left: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(left["off"], true);
    assert!(left.get("rows").is_none(), "{text}");
    assert_eq!(a.locals(), 0);
    assert!(relay_lines(&b.start("sb2", &b.repo)).is_empty());
}

#[cfg(feature = "relay")]
#[test]
fn a_wipe_from_another_computer_clears_this_ones_records_and_nothing_new_is_written() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    assert_eq!(a.rows().len(), 1);
    assert!(a.locals() > 0);

    assert!(record::lay_down(
        &b.paths(),
        &b.device(),
        Some(Timestamp::now()),
        Timestamp::now()
    ));
    a.edit("sa", &a.repo, &a.repo.join("a.txt"));

    assert_eq!(a.locals(), 0);
    let text = a.traveller_text().unwrap();
    let left: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(left["off"], true);
    assert!(left.get("rows").is_none());
}

#[cfg(feature = "relay")]
#[test]
fn a_named_computer_is_called_by_its_name() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    let mut store = Store::open(a.paths().store(), DeviceId(a.device())).unwrap();
    store
        .append(Op::DeviceNamed {
            d: DeviceId(a.device()),
            name: "Studio".into(),
            os: None,
        })
        .unwrap();
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    let said = b.start("sb", &b.repo);
    assert!(said.contains("On Studio at "), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn nothing_the_travelling_file_ever_held_has_a_path_a_url_a_host_or_the_repo_name() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo("https://user:token@github.com/example/relay-test.git");
    a.enable(&[NORMALIZED]);
    let moments = |session: &str, cwd: &Path| {
        a.start(session, cwd);
        std::fs::write(cwd.join(format!("{session}.txt")), "x").unwrap();
        a.edit(session, cwd, &cwd.join(format!("{session}.txt")));
        a.shell(session, cwd, "git add .");
        a.stop(session, cwd);
        assert_private(&a.traveller_text().unwrap(), &[cwd]);
    };
    moments("s-one", &a.repo);
    git(&a.repo, &["checkout", "-q", "-b", "feat/privacy-check"]);
    moments("s-two", &a.repo);
    let text = a.traveller_text().unwrap();
    assert!(!text.contains("token") && !text.contains("user"), "{text}");
}

#[cfg(feature = "relay")]
#[test]
fn a_git_that_cannot_run_here_leaves_no_here_line_but_still_says_what_the_other_left() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let b = world.machine("b");
    b.clone_from(&a);
    std::fs::write(a.repo.join("dirty.txt"), "x").unwrap();
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);
    b.no_git.set(true);
    let said = b.start("sb", &b.repo);
    let lines = relay_lines(&said);
    assert_eq!(lines.len(), 1, "{said}");
    assert!(lines[0].contains("1 file uncommitted"), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn a_clean_pushed_branch_where_this_computer_stands_too_says_nothing() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let first = git(&a.repo, &["rev-parse", "HEAD"]);
    git(&a.repo, &["update-ref", "refs/remotes/origin/main", &first]);
    git(
        &a.repo,
        &["branch", "--set-upstream-to=origin/main", "main"],
    );
    let b = world.machine("b");
    b.clone_from(&a);
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);
    assert_eq!(a.rows()[0]["upstream"], "set");
    let said = b.start("sb", &b.repo);
    assert!(relay_lines(&said).is_empty(), "{said}");
}

#[cfg(feature = "relay")]
#[test]
fn the_same_clean_branch_with_a_commit_not_pushed_still_speaks() {
    let world = World::new();
    let a = world.machine("a");
    a.init_repo(ORIGIN);
    let first = git(&a.repo, &["rev-parse", "HEAD"]);
    git(&a.repo, &["update-ref", "refs/remotes/origin/main", &first]);
    git(
        &a.repo,
        &["branch", "--set-upstream-to=origin/main", "main"],
    );
    let b = world.machine("b");
    b.clone_from(&a);
    std::fs::write(a.repo.join("more.txt"), "m").unwrap();
    git(&a.repo, &["add", "."]);
    git(&a.repo, &["commit", "-q", "-m", "second"]);
    git(&b.repo, &["pull", "-q", &a.repo.to_string_lossy(), "main"]);
    a.enable(&[NORMALIZED]);
    b.enable(&[NORMALIZED]);
    a.start("sa", &a.repo);
    a.stop("sa", &a.repo);
    let said = b.start("sb", &b.repo);
    assert!(
        relay_lines(&said)[0].contains("1 commit not pushed"),
        "{said}"
    );
}
