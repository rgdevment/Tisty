use super::*;
use std::process::{Command, Stdio};

const OID: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";

fn header(branch: &str, upstream: Option<&str>, ab: Option<&str>) -> String {
    let mut said = format!("# branch.oid {OID}\n# branch.head {branch}\n");
    if let Some(upstream) = upstream {
        said.push_str(&format!("# branch.upstream {upstream}\n"));
    }
    if let Some(ab) = ab {
        said.push_str(&format!("# branch.ab {ab}\n"));
    }
    said
}

fn said_of(text: &str) -> String {
    read(text).unwrap().said()
}

#[test]
fn a_clean_branch_in_step_with_its_upstream_says_nothing_to_push() {
    let text = header("feat/x", Some("origin/feat/x"), Some("+0 -0"));
    assert_eq!(
        said_of(&text),
        "Git in this folder now: feat/x at a1b2c3d, nothing uncommitted, nothing to push."
    );
}

#[test]
fn the_commit_is_cut_to_seven_characters() {
    let tree = read(&header("main", Some("origin/main"), Some("+0 -0"))).unwrap();
    assert_eq!(tree.commit.as_deref(), Some("a1b2c3d"));
    assert_eq!(tree.branch.as_deref(), Some("main"));
    assert_eq!(tree.upstream.as_deref(), Some("origin/main"));
    assert!(tree.tracked);
}

#[test]
fn commits_not_pushed_and_commits_behind_are_counted() {
    let text = header("feat/x", Some("origin/feat/x"), Some("+1 -3"));
    assert_eq!(
        said_of(&text),
        "Git in this folder now: feat/x at a1b2c3d, nothing uncommitted, 1 commit not pushed, 3 behind upstream at last fetch."
    );
}

#[test]
fn several_commits_not_pushed_are_said_in_the_plural() {
    let text = header("feat/x", Some("origin/feat/x"), Some("+4 -0"));
    assert!(said_of(&text).ends_with("nothing uncommitted, 4 commits not pushed."));
}

#[test]
fn only_behind_is_said_alone() {
    let text = header("feat/x", Some("origin/feat/x"), Some("+0 -2"));
    assert!(said_of(&text).ends_with("nothing uncommitted, 2 behind upstream at last fetch."));
}

#[test]
fn a_branch_with_no_upstream_says_pushed_or_not_is_unknown() {
    let text = header("feat/x", None, None);
    assert_eq!(
        said_of(&text),
        "Git in this folder now: feat/x at a1b2c3d, nothing uncommitted, no upstream set, so pushed or not is unknown."
    );
}

#[test]
fn an_upstream_that_is_gone_says_so() {
    let text = header("feat/x", Some("origin/feat/x"), None);
    assert!(said_of(&text).ends_with("nothing uncommitted, its upstream is gone."));
}

#[test]
fn a_detached_head_has_no_upstream_segment() {
    let text = header("(detached)", None, None);
    assert_eq!(
        said_of(&text),
        "Git in this folder now: detached at a1b2c3d, nothing uncommitted."
    );
}

#[test]
fn a_repo_with_no_commits_yet_has_no_upstream_segment() {
    let text = "# branch.oid (initial)\n# branch.head main\n";
    let tree = read(text).unwrap();
    assert_eq!(tree.commit, None);
    assert_eq!(
        tree.said(),
        "Git in this folder now: main, no commits yet, nothing uncommitted."
    );
}

#[test]
fn no_branch_and_no_commit_says_no_commits_yet() {
    let text = "# branch.oid (initial)\n# branch.head (detached)\n";
    assert_eq!(
        said_of(text),
        "Git in this folder now: no commits yet, nothing uncommitted."
    );
}

#[test]
fn changed_renamed_untracked_and_unmerged_files_are_all_counted() {
    let mut text = header("feat/x", Some("origin/feat/x"), Some("+0 -0"));
    text.push_str("1 .M N... 100644 100644 100644 aaa bbb src/a.rs\n");
    text.push_str("2 R. N... 100644 100644 100644 aaa bbb R100 src/b.rs\tsrc/c.rs\n");
    text.push_str("u UU N... 100644 100644 100644 100644 aaa bbb ccc src/d.rs\n");
    text.push_str("? notes.txt\n");
    text.push_str("! ignored.log\n");
    let tree = read(&text).unwrap();
    assert_eq!(tree.uncommitted, 4);
    assert!(tree.said().contains("4 files uncommitted"));
}

#[test]
fn one_file_uncommitted_is_said_in_the_singular() {
    let mut text = header("feat/x", Some("origin/feat/x"), Some("+0 -0"));
    text.push_str("? notes.txt\n");
    assert!(said_of(&text).contains("1 file uncommitted"));
}

#[test]
fn a_branch_name_over_forty_eight_characters_is_clipped_with_an_ellipsis() {
    let long = "a".repeat(60);
    let text = header(&long, Some("origin/x"), Some("+0 -0"));
    let said = said_of(&text);
    let clipped = format!("{}…", "a".repeat(48));
    assert!(said.contains(&format!("{clipped} at a1b2c3d")), "{said}");
    assert!(!said.contains(&"a".repeat(49)), "{said}");
}

#[test]
fn a_branch_of_exactly_forty_eight_characters_is_not_clipped() {
    let exact = "b".repeat(48);
    let text = header(&exact, Some("origin/x"), Some("+0 -0"));
    let said = said_of(&text);
    assert!(said.contains(&format!("{exact} at ")), "{said}");
    assert!(!said.contains('…'), "{said}");
}

#[test]
fn a_branch_of_wide_characters_is_clipped_on_a_character_boundary() {
    let long = "ñ".repeat(60);
    let text = header(&long, None, None);
    let said = said_of(&text);
    assert!(said.contains(&format!("{}…", "ñ".repeat(48))), "{said}");
}

#[test]
fn garbage_or_empty_input_reads_as_nothing() {
    assert_eq!(read(""), None);
    assert_eq!(read("fatal: not a git repository\n"), None);
    assert_eq!(
        read("1 .M N... 100644 100644 100644 aaa bbb src/a.rs\n"),
        None
    );
    assert_eq!(read("# branch.head main\n"), None);
}

#[test]
fn an_empty_folder_name_reads_as_nothing() {
    assert_eq!(here(""), None);
    assert_eq!(here("   "), None);
}

#[test]
fn a_folder_that_does_not_exist_reads_as_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(here(tmp.path().join("nope").to_str().unwrap()), None);
}

fn git_exists() -> bool {
    Command::new("git")
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|one| one.success())
}

fn git(at: &Path, args: &[&str]) {
    let done = Command::new("git")
        .args(["-c", "user.name=T", "-c", "user.email=t@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(at)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap();
    assert!(done.success(), "git {args:?}");
}

fn committed(at: &Path) {
    git(at, &["init"]);
    std::fs::write(at.join("a.txt"), "a").unwrap();
    git(at, &["add", "."]);
    git(at, &["commit", "-m", "first"]);
}

#[test]
fn a_folder_that_is_not_a_repo_reads_as_nothing() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    assert_eq!(here(tmp.path().to_str().unwrap()), None);
}

#[test]
fn a_fresh_repo_with_no_commits_reads_as_no_commits_yet() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    git(tmp.path(), &["init"]);
    let tree = here(tmp.path().to_str().unwrap()).unwrap();
    assert_eq!(tree.commit, None);
    assert_eq!(tree.branch.as_deref(), Some("main"));
    assert_eq!(
        tree.said(),
        "Git in this folder now: main, no commits yet, nothing uncommitted."
    );
}

#[test]
fn a_clean_repo_with_a_commit_and_no_upstream_reads_so() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    committed(tmp.path());
    let said = here(tmp.path().to_str().unwrap()).unwrap().said();
    assert!(
        said.starts_with("Git in this folder now: main at "),
        "{said}"
    );
    assert!(
        said.ends_with("nothing uncommitted, no upstream set, so pushed or not is unknown."),
        "{said}"
    );
}

#[test]
fn a_dirty_repo_counts_its_changed_and_untracked_files() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    committed(tmp.path());
    std::fs::write(tmp.path().join("a.txt"), "changed").unwrap();
    std::fs::write(tmp.path().join("b.txt"), "new").unwrap();
    let tree = here(tmp.path().to_str().unwrap()).unwrap();
    assert_eq!(tree.uncommitted, 2);
    assert!(tree.said().contains("2 files uncommitted"));
}

#[test]
fn a_repo_that_configures_an_fsmonitor_command_never_runs_it() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    let repo = tmp.path().join("repo");
    std::fs::create_dir(&repo).unwrap();
    committed(&repo);
    let marker = tmp.path().join("ran.txt");
    let command = format!(
        "echo x > \"{}\"",
        marker.display().to_string().replace('\\', "/")
    );
    git(&repo, &["config", "core.fsmonitor", &command]);
    git(&repo, &["status"]);
    if !marker.exists() {
        return;
    }
    std::fs::remove_file(&marker).unwrap();

    let tree = here(repo.to_str().unwrap());

    assert!(tree.is_some());
    assert!(!marker.exists());
}

fn git_in(at: &std::path::Path, args: &[&str]) {
    let out = std::process::Command::new("git")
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
        .output()
        .unwrap();
    assert!(out.status.success(), "{args:?}: {out:?}");
}

#[test]
fn has_commit_says_yes_for_a_commit_here_no_for_one_that_is_not_and_nothing_for_junk() {
    let dir = tempfile::tempdir().unwrap();
    git_in(dir.path(), &["init", "-q"]);
    std::fs::write(dir.path().join("a"), "a").unwrap();
    git_in(dir.path(), &["add", "."]);
    git_in(dir.path(), &["commit", "-q", "-m", "one"]);
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--short=7", "HEAD"])
        .current_dir(dir.path())
        .output()
        .unwrap();
    let head = String::from_utf8(out.stdout).unwrap().trim().to_string();
    let at = dir.path().to_string_lossy().to_string();

    assert_eq!(has_commit(&at, &head), Some(true));
    assert_eq!(has_commit(&at, "0000000"), Some(false));
    assert_eq!(has_commit(&at, ""), None);
    assert_eq!(has_commit(&at, "--all"), None);
    assert_eq!(has_commit(&at, "zzzzzzz"), None);
}

#[test]
fn has_commit_outside_a_repository_is_a_no() {
    let dir = tempfile::tempdir().unwrap();
    let at = dir.path().to_string_lossy().to_string();
    assert_eq!(has_commit(&at, "abcdef0"), None);
}

#[test]
fn commits_off_the_remote_main_branch_are_said_for_no_upstream_but_never_for_a_gone_one() {
    let mut none = read(&header("feat/x", None, None)).unwrap();
    assert!(
        none.said()
            .ends_with("no upstream set, so pushed or not is unknown.")
    );
    none.ahead = 1;
    assert!(
        none.said().ends_with(
            "nothing uncommitted, no upstream set, 1 commit not on the remote's main branch."
        ),
        "{}",
        none.said()
    );
    none.ahead = 3;
    assert!(
        none.said()
            .ends_with("no upstream set, 3 commits not on the remote's main branch."),
        "{}",
        none.said()
    );

    let mut gone = read(&header("feat/x", Some("origin/feat/x"), None)).unwrap();
    assert!(
        gone.said()
            .ends_with("nothing uncommitted, its upstream is gone.")
    );
    gone.ahead = 2;
    assert!(
        gone.said()
            .ends_with("nothing uncommitted, its upstream is gone."),
        "{}",
        gone.said()
    );
}

#[test]
fn a_squashed_branch_with_a_gone_upstream_counts_no_commits_off_the_remote_main_branch() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    committed(tmp.path());
    git(
        tmp.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    git(tmp.path(), &["switch", "-c", "feat/x"]);
    std::fs::write(tmp.path().join("b.txt"), "b").unwrap();
    git(tmp.path(), &["add", "."]);
    git(tmp.path(), &["commit", "-m", "b"]);
    git(
        tmp.path(),
        &[
            "config",
            "remote.origin.url",
            "https://example.invalid/r.git",
        ],
    );
    git(
        tmp.path(),
        &[
            "config",
            "remote.origin.fetch",
            "+refs/heads/*:refs/remotes/origin/*",
        ],
    );
    git(tmp.path(), &["config", "branch.feat/x.remote", "origin"]);
    git(
        tmp.path(),
        &["config", "branch.feat/x.merge", "refs/heads/feat/x"],
    );
    let folder = tmp.path().to_str().unwrap();

    let tree = here(folder).unwrap();
    assert_eq!(tree.ahead, 0);
    assert!(!tree.tracked);
    assert!(tree.upstream.is_some());
    assert!(
        tree.said()
            .ends_with("nothing uncommitted, its upstream is gone."),
        "{}",
        tree.said()
    );

    std::fs::write(tmp.path().join("d.txt"), "d").unwrap();
    let dirty = here(folder).unwrap();
    assert_eq!(dirty.uncommitted, 1);
    assert_eq!(dirty.ahead, 0);
}

#[test]
fn a_branch_with_no_upstream_counts_its_commits_off_the_remote_main_branch() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    committed(tmp.path());
    git(
        tmp.path(),
        &["update-ref", "refs/remotes/origin/main", "HEAD"],
    );
    let folder = tmp.path().to_str().unwrap();
    assert_eq!(
        here(folder).unwrap().ahead,
        0,
        "level with the remote's main"
    );

    git(tmp.path(), &["switch", "-c", "feat/x"]);
    for name in ["b.txt", "c.txt"] {
        std::fs::write(tmp.path().join(name), name).unwrap();
        git(tmp.path(), &["add", "."]);
        git(tmp.path(), &["commit", "-m", name]);
    }

    let tree = here(folder).unwrap();
    assert_eq!(tree.ahead, 2);
    assert!(
        tree.said()
            .ends_with("no upstream set, 2 commits not on the remote's main branch."),
        "{}",
        tree.said()
    );
}

#[test]
fn with_no_remote_main_branch_to_measure_from_nothing_is_counted() {
    if !git_exists() {
        return;
    }
    let tmp = tempfile::tempdir().unwrap();
    committed(tmp.path());

    let tree = here(tmp.path().to_str().unwrap()).unwrap();

    assert_eq!(tree.ahead, 0);
    assert!(
        tree.said()
            .ends_with("no upstream set, so pushed or not is unknown.")
    );
}
