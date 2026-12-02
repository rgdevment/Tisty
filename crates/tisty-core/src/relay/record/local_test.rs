use super::*;

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn now() -> Timestamp {
    at("2026-12-01T12:00:00Z")
}

fn git() -> Git {
    Git {
        branch: Some("feat/x".into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 2,
        ahead: 1,
        behind: 0,
        upstream: Upstream::Set,
    }
}

fn local(folder: &str, last: Timestamp) -> Local {
    let mut one = Local::fresh(folder, last);
    one.origin = Some("github.com/a/b".into());
    one.client = Some("claude-code".into());
    one.git = Some(git());
    one.checked = Some(last);
    one
}

#[test]
fn a_session_name_with_dots_slashes_or_nothing_has_no_file() {
    let cache = tempfile::tempdir().unwrap();
    for bad in ["", "..", "a/b", "a\\b", "a b", "../x", &"s".repeat(65)] {
        assert_eq!(file(cache.path(), bad, "/work"), None, "{bad:?}");
        assert!(!keep(cache.path(), bad, &local("/work", now())));
    }
    let good = file(cache.path(), "s-1_a", "/work").unwrap();
    assert!(good.starts_with(folder(cache.path())));
    assert!(good.extension().is_some_and(|ext| ext == "json"));
}

#[test]
fn the_same_session_in_two_folders_keeps_two_files() {
    let cache = tempfile::tempdir().unwrap();
    assert_ne!(
        file(cache.path(), "s1", "/one"),
        file(cache.path(), "s1", "/two")
    );
    assert_eq!(
        file(cache.path(), "s1", "/one"),
        file(cache.path(), "s1", "/one")
    );
}

#[test]
fn what_is_kept_is_held_back_the_same() {
    let cache = tempfile::tempdir().unwrap();
    let one = local("/work", now());
    assert!(keep(cache.path(), "s1", &one));
    assert_eq!(held(cache.path(), "s1", "/work"), Some(one));
    assert_eq!(held(cache.path(), "s1", "/other"), None);
    assert_eq!(held(cache.path(), "s2", "/work"), None);
}

#[test]
fn latest_takes_the_newest_folder_of_that_session_only() {
    let cache = tempfile::tempdir().unwrap();
    keep(
        cache.path(),
        "s1",
        &local("/old", at("2026-12-01T10:00:00Z")),
    );
    keep(
        cache.path(),
        "s1",
        &local("/new", at("2026-12-01T11:00:00Z")),
    );
    keep(
        cache.path(),
        "s1",
        &local("/new", at("2026-12-01T11:30:00Z")),
    );
    assert_eq!(latest(cache.path(), "s1").unwrap().folder, "/new");
    assert_eq!(latest(cache.path(), "s2"), None);
}

#[test]
fn a_session_whose_name_starts_like_another_is_not_confused_with_it() {
    let cache = tempfile::tempdir().unwrap();
    keep(
        cache.path(),
        "s1",
        &local("/short", at("2026-12-01T10:00:00Z")),
    );
    keep(
        cache.path(),
        "s1-extra",
        &local("/long", at("2026-12-01T11:00:00Z")),
    );
    assert_eq!(latest(cache.path(), "s1").unwrap().folder, "/short");
    assert_eq!(latest(cache.path(), "s1-extra").unwrap().folder, "/long");
    assert_eq!(latest(cache.path(), "s"), None);
}

#[test]
fn all_prunes_what_is_older_than_fourteen_days_and_broken_files() {
    let cache = tempfile::tempdir().unwrap();
    keep(
        cache.path(),
        "new",
        &local("/new", at("2026-12-01T11:00:00Z")),
    );
    keep(
        cache.path(),
        "old",
        &local("/old", at("2026-11-10T11:00:00Z")),
    );
    std::fs::write(folder(cache.path()).join("broken.json"), b"{ no").unwrap();
    std::fs::write(folder(cache.path()).join("note.txt"), b"keep me").unwrap();
    let found = all(cache.path(), now());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].folder, "/new");
    assert!(held(cache.path(), "old", "/old").is_none());
    assert!(!folder(cache.path()).join("broken.json").exists());
    assert!(folder(cache.path()).join("note.txt").exists());
}

#[test]
fn all_goes_newest_first_and_an_empty_cache_has_nothing() {
    let cache = tempfile::tempdir().unwrap();
    assert!(all(cache.path(), now()).is_empty());
    keep(cache.path(), "a", &local("/a", at("2026-12-01T09:00:00Z")));
    keep(cache.path(), "b", &local("/b", at("2026-12-01T11:00:00Z")));
    let folders: Vec<String> = all(cache.path(), now())
        .into_iter()
        .map(|one| one.folder)
        .collect();
    assert_eq!(folders, ["/b", "/a"]);
}

#[test]
fn forget_removes_every_local_record() {
    let cache = tempfile::tempdir().unwrap();
    keep(cache.path(), "a", &local("/a", now()));
    forget(cache.path());
    assert!(all(cache.path(), now()).is_empty());
    assert!(!folder(cache.path()).exists());
    forget(cache.path());
}

#[test]
fn a_local_turns_into_a_row_only_with_git_and_an_origin() {
    let one = local("/work", now());
    let row = one.row("store").unwrap();
    assert_eq!(row.repo.len(), 16);
    assert_eq!(row.branch.as_deref(), Some("feat/x"));
    assert_eq!(row.client.as_deref(), Some("claude-code"));

    let mut no_git = one.clone();
    no_git.git = None;
    assert!(no_git.row("store").is_none());
    let mut no_origin = one;
    no_origin.origin = None;
    assert!(no_origin.row("store").is_none());
}

#[test]
fn a_row_never_carries_what_does_not_pass_the_validators() {
    let mut one = local("/work", now());
    one.client = Some("not a client".into());
    one.task = Some("not a task".into());
    let git = one.git.as_mut().unwrap();
    git.commit = Some("ZZZ".into());
    git.uncommitted = u32::MAX;
    let row = one.row("store").unwrap();
    assert_eq!(row.client, None);
    assert_eq!(row.task, None);
    assert_eq!(row.commit, None);
    assert_eq!(row.uncommitted, format::COUNT_AT_MOST);
}

#[test]
fn a_branch_that_does_not_pass_the_validator_gives_no_row_at_all() {
    for bad in [
        "feat/añadir".to_string(),
        "a".repeat(101),
        "a=b".to_string(),
        "a,b".to_string(),
        "a!b".to_string(),
        "has space".to_string(),
        String::new(),
    ] {
        let mut one = local("/work", now());
        one.git.as_mut().unwrap().branch = Some(bad.clone());
        assert!(one.row("store").is_none(), "{bad:?}");
    }
}

#[test]
fn a_detached_head_still_gives_a_row_without_a_branch() {
    let mut one = local("/work", now());
    one.git.as_mut().unwrap().branch = None;
    let row = one.row("store").unwrap();
    assert_eq!(row.branch, None);
    assert!(row.commit.is_some());
}

#[test]
fn a_branch_of_a_hundred_characters_still_gives_a_row() {
    let mut one = local("/work", now());
    one.git.as_mut().unwrap().branch = Some("a".repeat(100));
    assert!(one.row("store").is_some());
}

#[test]
fn the_row_never_has_the_folder_or_the_origin_in_its_json() {
    let one = local("C:\\work\\secret-project", now());
    let said = String::from_utf8(
        format::Record {
            relay: format::VERSION,
            written: now(),
            rows: vec![one.row("store").unwrap()],
            off: false,
            wiped_all: None,
        }
        .bytes(),
    )
    .unwrap();
    for leak in ["secret", "work", "github", "C:", "\\\\"] {
        assert!(!said.contains(leak), "{leak}: {said}");
    }
}

#[test]
fn a_turn_is_open_until_it_ended_after_the_last_word() {
    let mut one = local("/work", at("2026-12-01T11:00:00Z"));
    assert!(one.open_turn());
    one.ended = Some(at("2026-12-01T11:00:01Z"));
    assert!(!one.open_turn());
    one.last = at("2026-12-01T11:05:00Z");
    assert!(one.open_turn());
}
