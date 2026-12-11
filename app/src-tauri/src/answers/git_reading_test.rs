use super::*;
use serde_json::json;
use std::process::Command;

const REPO: &str = "github.com/acme/tool";

fn later() -> std::time::Instant {
    std::time::Instant::now() + std::time::Duration::from_secs(20)
}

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

#[test]
fn the_denied_and_other_owner_answers_have_their_shape() {
    assert_eq!(
        serde_json::to_value(PrCommits::Denied {
            folder: "/x".into()
        })
        .unwrap(),
        json!({"found": "denied", "folder": "/x"})
    );
    assert_eq!(
        serde_json::to_value(PrCommits::OtherOwner {
            folder: "/x".into(),
            allow: "git config --global --add safe.directory /x".into()
        })
        .unwrap(),
        json!({"found": "otherOwner", "folder": "/x", "allow": "git config --global --add safe.directory /x"})
    );
    assert_eq!(
        serde_json::to_value(RepoChosen::Denied).unwrap(),
        json!({"chosen": "denied"})
    );
}

#[test]
fn the_files_settings_page_is_refused_off_macos() {
    if tisty_platform::Current::NAME == "macOS" {
        return;
    }
    let refused = open_files_settings().unwrap_err();
    assert_eq!(refused.code, "cannotOpen");
}

fn usage_keys(plist: &str) -> Vec<&str> {
    plist
        .split("<key>")
        .skip(1)
        .filter_map(|part| part.split_once("</key>").map(|(key, _)| key))
        .filter(|key| key.starts_with("NS") && key.ends_with("UsageDescription"))
        .collect()
}

fn translated(strings: &str) -> Vec<(&str, &str)> {
    strings
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("/*"))
        .map(|line| {
            let body = line
                .strip_suffix(';')
                .unwrap_or_else(|| panic!("no closing semicolon: {line}"));
            let (key, value) = body
                .split_once("\" = \"")
                .unwrap_or_else(|| panic!("not a \"Key\" = \"Value\"; line: {line}"));
            let key = key.strip_prefix('"').expect("key opens with a quote");
            let value = value.strip_suffix('"').expect("value closes with a quote");
            assert!(!value.is_empty() && !value.contains('"'), "{line}");
            (key, value)
        })
        .collect()
}

#[test]
fn every_usage_description_of_info_plist_is_translated_once_in_each_language() {
    let keys = usage_keys(include_str!("../../Info.plist"));
    assert_eq!(keys.len(), 5, "{keys:?}");
    for (language, strings) in [
        ("es", include_str!("../../macos/es.lproj/InfoPlist.strings")),
        ("fr", include_str!("../../macos/fr.lproj/InfoPlist.strings")),
    ] {
        let lines = translated(strings);
        for key in &keys {
            let count = lines.iter().filter(|(one, _)| one == key).count();
            assert_eq!(count, 1, "{key} in {language}");
        }
        assert_eq!(lines.len(), keys.len(), "extra keys in {language}");
    }
}

#[test]
fn the_bundle_maps_both_translations_into_the_app_resources() {
    let config: serde_json::Value =
        serde_json::from_str(include_str!("../../tauri.conf.json")).unwrap();
    let files = &config["bundle"]["macOS"]["files"];
    for language in ["es", "fr"] {
        let into = format!("Resources/{language}.lproj/InfoPlist.strings");
        let from = format!("macos/{language}.lproj/InfoPlist.strings");
        assert_eq!(files[&into], json!(from), "{into}");
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join(&from)
                .is_file(),
            "{from}"
        );
    }
}

fn asked_with(first: Vec<Reading>) -> (Reading, usize) {
    let calls = std::cell::Cell::new(0usize);
    let mut answers = first.into_iter();
    let answers = std::cell::RefCell::new(&mut answers);
    let got = read_twice(|| {
        calls.set(calls.get() + 1);
        answers.borrow_mut().next().unwrap()
    });
    (got, calls.get())
}

fn kept() -> Reading {
    Reading::Read(Line {
        tip: local_git::Tip::Branch,
        branch: None,
        commit: "abc".into(),
        base: None,
        count: None,
        behind_base: None,
        merged_by: None,
        upstream: None,
        merging: None,
        commits: vec![],
    })
}

#[test]
fn an_unread_first_answer_is_asked_again_and_the_second_stands() {
    let (got, calls) = asked_with(vec![Reading::Unread, kept()]);
    assert!(matches!(got, Reading::Read(_)));
    assert_eq!(calls, 2);

    let (got, calls) = asked_with(vec![Reading::Unread, Reading::Unread]);
    assert!(matches!(got, Reading::Unread));
    assert_eq!(calls, 2);
}

#[test]
fn any_answer_but_unread_is_asked_once() {
    for first in [
        Reading::Missing,
        Reading::NoGit,
        Reading::Denied,
        Reading::OtherOwner("bob".into()),
        kept(),
    ] {
        let (_, calls) = asked_with(vec![first]);
        assert_eq!(calls, 1);
    }
}

#[test]
fn a_record_with_no_repo_and_no_link_has_no_standing() {
    let cache = tempfile::tempdir().unwrap();
    assert_eq!(
        standing_in(cache.path(), None, Some("feat/x"), None, None, later()),
        None
    );
}

#[test]
fn a_repo_whose_folder_is_unknown_has_no_label() {
    let cache = tempfile::tempdir().unwrap();
    assert_eq!(
        standing_in(
            cache.path(),
            Some(REPO),
            Some("feat/x"),
            None,
            None,
            later()
        ),
        None
    );
}

#[test]
fn the_repo_comes_from_the_link_when_the_record_has_none() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let url = "https://github.com/acme/tool/pull/5";
    let got = standing_in(cache.path(), None, Some("feat/x"), None, Some(url), later()).unwrap();
    assert_eq!(got.said, "notPushed");
}

#[test]
fn a_kept_folder_says_how_many_commits_are_not_pushed() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    let got = standing_in(
        cache.path(),
        Some(REPO),
        Some("feat/x"),
        None,
        None,
        later(),
    )
    .unwrap();
    assert_eq!(got.said, "notPushed");
    assert_eq!(got.commits, Some(1));
    assert_eq!(got.dirty_in, None);
    assert_eq!(
        serde_json::to_value(&got).unwrap(),
        json!({"said": "notPushed", "commits": 1})
    );
}

#[test]
fn uncommitted_files_in_the_worktree_name_the_folder() {
    let cache = tempfile::tempdir().unwrap();
    let dir = tool();
    local_git::remember(cache.path(), REPO, dir.path()).unwrap();
    std::fs::write(dir.path().join("loose.txt"), "x").unwrap();
    let got = standing_in(
        cache.path(),
        Some(REPO),
        Some("feat/x"),
        None,
        None,
        later(),
    )
    .unwrap();
    assert!(got.dirty_in.is_some(), "{got:?}");
    assert_eq!(
        serde_json::to_value(&got).unwrap()["dirtyIn"],
        json!(got.dirty_in)
    );
}
