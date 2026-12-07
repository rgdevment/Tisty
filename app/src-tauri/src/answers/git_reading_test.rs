use super::*;
use serde_json::json;
use std::process::Command;

const REPO: &str = "github.com/acme/tool";

fn git_in(at: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn cloned(origin: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git_in(dir.path(), &["init", "-q", "-b", "main"]);
    git_in(dir.path(), &["remote", "add", "origin", origin]);
    std::fs::write(dir.path().join("a.txt"), "a").unwrap();
    git_in(dir.path(), &["add", "-A"]);
    git_in(dir.path(), &["commit", "-q", "-m", "base"]);
    git_in(dir.path(), &["switch", "-q", "-c", "feat/x"]);
    std::fs::write(dir.path().join("b.txt"), "b").unwrap();
    git_in(dir.path(), &["add", "-A"]);
    git_in(dir.path(), &["commit", "-q", "-m", "first"]);
    dir
}

fn tool() -> tempfile::TempDir {
    cloned("https://github.com/acme/tool.git")
}

#[test]
fn an_unknown_repo_has_no_folder() {
    let cache = tempfile::tempdir().unwrap();
    let got = commits_in(cache.path(), REPO, Some("feat/x"), None);
    assert!(matches!(got, PrCommits::NoFolder));
    assert_eq!(
        serde_json::to_value(&got).unwrap(),
        json!({"found": "noFolder"})
    );
}

#[test]
fn a_kept_folder_reads_the_branch() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let got = commits_in(cache.path(), REPO, Some("feat/x"), None);
    let PrCommits::Read { folder, line } = got else {
        panic!("expected a read");
    };
    assert_eq!(Path::new(&folder), dir.path());
    assert_eq!(line.branch.as_deref(), Some("feat/x"));
    assert_eq!(line.commits.len(), 1);
    assert_eq!(line.commits[0].subject, "first");
}

#[test]
fn a_kept_folder_without_that_branch_is_missing() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let got = commits_in(cache.path(), REPO, Some("nope"), None);
    let PrCommits::Missing { folder } = got else {
        panic!("expected missing");
    };
    assert_eq!(Path::new(&folder), dir.path());
}

#[test]
fn a_folder_whose_git_cannot_be_read_is_unread() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join(".git")).unwrap();
    std::fs::write(
        dir.path().join(".git").join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/acme/tool\n",
    )
    .unwrap();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let got = commits_in(cache.path(), REPO, Some("feat/x"), None);
    assert!(matches!(got, PrCommits::Unread { .. }));
}

#[test]
fn choosing_the_right_folder_keeps_it() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    let inner = dir.path().join("src");
    std::fs::create_dir_all(&inner).unwrap();
    let got = chosen_in(cache.path(), REPO, &inner).ok().unwrap();
    let RepoChosen::Kept { folder } = got else {
        panic!("expected kept");
    };
    assert_eq!(Path::new(&folder), dir.path());
    assert_eq!(
        local_git::found(cache.path(), REPO).as_deref(),
        Some(dir.path())
    );
}

#[test]
fn choosing_a_folder_of_another_repo_says_which() {
    let cache = tempfile::tempdir().unwrap();
    let dir = cloned("https://github.com/acme/else");
    let got = chosen_in(cache.path(), REPO, dir.path()).ok().unwrap();
    let RepoChosen::Other { origin } = got else {
        panic!("expected other");
    };
    assert_eq!(origin.as_deref(), Some("github.com/acme/else"));
    assert!(local_git::folders(cache.path(), REPO).is_empty());
}

#[test]
fn choosing_a_folder_outside_any_repo_says_so() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let got = chosen_in(cache.path(), REPO, dir.path()).ok().unwrap();
    assert!(matches!(got, RepoChosen::NoRepo));
}

#[test]
fn the_answers_are_tagged_and_camel_cased() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let got = commits_in(cache.path(), REPO, Some("feat/x"), None);
    let said = serde_json::to_value(&got).unwrap();
    assert_eq!(said["found"], "read");
    assert!(said["folder"].is_string());
    let line = &said["line"];
    assert_eq!(line["tip"], "branch");
    assert!(line.get("behindBase").is_some());
    assert!(line.get("behind_base").is_none());
    assert!(line["mergedBy"].is_null());
    assert!(line.get("merged_by").is_none());
    assert!(line["upstream"].is_null());
    let commit = &line["commits"][0];
    assert_eq!(commit["subject"], "first");
    assert_eq!(commit["moreFiles"], 0);
    assert_eq!(
        commit["files"][0],
        json!({"path": "b.txt", "change": "added"})
    );
    assert!(commit["at"].is_string());

    assert_eq!(
        serde_json::to_value(PrCommits::Missing {
            folder: "/x".into()
        })
        .unwrap(),
        json!({"found": "missing", "folder": "/x"})
    );
    assert_eq!(
        serde_json::to_value(PrCommits::Unread {
            folder: "/x".into()
        })
        .unwrap(),
        json!({"found": "unread", "folder": "/x"})
    );
    assert_eq!(
        serde_json::to_value(PrCommits::NoGit {
            folder: "/x".into()
        })
        .unwrap(),
        json!({"found": "noGit", "folder": "/x"})
    );
    assert_eq!(
        serde_json::to_value(RepoChosen::Kept {
            folder: "/x".into()
        })
        .unwrap(),
        json!({"chosen": "kept", "folder": "/x"})
    );
    assert_eq!(
        serde_json::to_value(RepoChosen::Other { origin: None }).unwrap(),
        json!({"chosen": "other", "origin": null})
    );
    assert_eq!(
        serde_json::to_value(RepoChosen::NoRepo).unwrap(),
        json!({"chosen": "noRepo"})
    );
}
