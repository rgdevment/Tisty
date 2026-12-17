use super::*;
use std::process::Command;

fn git_in(at: &Path, args: &[&str]) {
    let out = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(["-c", "commit.gpgsign=false"])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
}

fn repo_with_commit() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().unwrap();
    git_in(dir.path(), &["init", "-q", "-b", "main"]);
    git_in(
        dir.path(),
        &["commit", "-q", "--allow-empty", "-m", "first"],
    );
    let said = ran(dir.path(), &["rev-parse", "HEAD"]).unwrap();
    (dir, said.said.trim().to_string())
}

#[test]
fn a_reader_within_the_cap_is_kept_whole_and_not_cut() {
    let (kept, cut) = drained(std::io::repeat(b'x').take(SAID_AT_MOST as u64)).unwrap();
    assert_eq!(kept.len(), SAID_AT_MOST);
    assert!(!cut);
}

#[test]
fn a_reader_past_the_cap_keeps_only_the_cap_and_says_it_was_cut() {
    let (kept, cut) = drained(std::io::repeat(b'x').take(SAID_AT_MOST as u64 + 1_000)).unwrap();
    assert_eq!(kept.len(), SAID_AT_MOST);
    assert!(cut);
}

#[test]
fn a_small_reader_is_kept_as_it_came() {
    let (kept, cut) = drained(&b"hello"[..]).unwrap();
    assert_eq!(kept, b"hello");
    assert!(!cut);
}

#[test]
fn a_failing_reader_gives_nothing() {
    struct Broken;
    impl Read for Broken {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("broken"))
        }
    }
    assert!(drained(Broken).is_none());
}

#[test]
fn git_outside_a_repo_ends_with_a_non_zero_code() {
    let dir = tempfile::tempdir().unwrap();
    let got = ran(dir.path(), &["rev-parse", "--git-dir"]).unwrap();
    assert!(!got.fine());
    assert_ne!(got.code, Some(0));
    assert!(got.code.is_some());
}

#[test]
fn git_that_works_is_fine_and_says_what_it_printed() {
    let dir = tempfile::tempdir().unwrap();
    let got = ran(dir.path(), &["--version"]).unwrap();
    assert!(got.fine());
    assert!(got.said.starts_with("git version"));
    assert!(!got.cut);
}

#[test]
fn only_four_to_sixty_four_hex_digits_are_a_hash() {
    assert!(is_hash("abcd"));
    assert!(is_hash(&"A1".repeat(32)));
    assert!(!is_hash("abc"));
    assert!(!is_hash(&"a".repeat(65)));
    assert!(!is_hash("zzzz"));
    assert!(!is_hash("--all"));
    assert!(!is_hash(""));
}

#[test]
fn a_commit_that_exists_is_found() {
    let (dir, hash) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), &hash), Some(true));
    assert_eq!(has_commit(dir.path(), &hash[..8]), Some(true));
}

#[test]
fn a_commit_that_does_not_exist_is_not_found() {
    let (dir, _) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), "deadbeefdeadbeef"), Some(false));
}

#[test]
fn something_that_is_not_a_hash_or_a_folder_without_a_repo_is_unknown() {
    let (dir, _) = repo_with_commit();
    assert_eq!(has_commit(dir.path(), "main"), None);
    let outside = tempfile::tempdir().unwrap();
    assert_eq!(has_commit(outside.path(), "deadbeef"), None);
}

#[test]
fn a_wait_asked_is_kept_between_the_person_s_own_and_a_minute() {
    assert_eq!(asked_wait(None), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some("soon")), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some("1")), WAITED_AT_MOST);
    assert_eq!(asked_wait(Some(" 20000 ")), Duration::from_secs(20));
    assert_eq!(asked_wait(Some("999999999")), Duration::from_secs(60));
}
