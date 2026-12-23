use super::*;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;

use crate::local_git::in_time::in_time;

// Pushes go to a bare repo in a temp folder: the person's own git hooks and config stay out of it.
fn git_alone() -> Command {
    let mut git = Command::new("git");
    git.env(
        "GIT_CONFIG_GLOBAL",
        std::env::temp_dir().join("tisty-test-no-global-gitconfig"),
    )
    .env("GIT_CONFIG_NOSYSTEM", "1");
    git
}

fn git_in(at: &Path, args: &[&str]) -> String {
    let mut git = git_alone();
    git.args(["-c", "user.name=Ana", "-c", "user.email=ana@example.com"])
        .args([
            "-c",
            "commit.gpgsign=false",
            "-c",
            "init.defaultBranch=main",
        ])
        .args(args)
        .current_dir(at);
    let out = in_time(&mut git);
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

struct Fixture {
    _tmp: tempfile::TempDir,
    work: PathBuf,
}

impl Fixture {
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
            &["remote", "add", "origin", origin.to_str().unwrap()],
        );
        let me = Self { _tmp: tmp, work };
        me.commit("a.txt", "one\n", "first");
        git_in(&me.work, &["push", "-q", "-u", "origin", "main"]);
        git_in(&me.work, &["remote", "set-head", "origin", "main"]);
        me
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(&self.work, args)
    }

    fn commit(&self, file: &str, text: &str, subject: &str) -> String {
        std::fs::write(self.work.join(file), text).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
        self.git(&["rev-parse", "HEAD"])
    }

    fn feature(&self) -> String {
        self.git(&["switch", "-q", "-c", "feat/x"]);
        self.commit("b.txt", "b\n", "add b");
        self.commit("c.txt", "c\n", "add c")
    }

    fn read(&self, branch: Option<&str>, commit: Option<&str>) -> Reading {
        commits(&self.work, branch, commit)
    }

    fn line(&self, branch: Option<&str>, commit: Option<&str>) -> Line {
        match self.read(branch, commit) {
            Reading::Read(line) => line,
            other => panic!("expected a line, got {other:?}"),
        }
    }
}

#[test]
fn a_local_branch_reads_its_commits_newest_first_with_files_author_and_message() {
    let fx = Fixture::new();
    fx.git(&["switch", "-q", "-c", "feat/x"]);
    std::fs::write(fx.work.join("a.txt"), "two\n").unwrap();
    std::fs::write(fx.work.join("b.txt"), "b\n").unwrap();
    fx.git(&["add", "-A"]);
    fx.git(&[
        "commit",
        "-q",
        "-m",
        "add b and edit a",
        "-m",
        "Because it helps.",
    ]);
    fx.git(&["rm", "-q", "b.txt"]);
    let tip = {
        fx.git(&["commit", "-q", "-m", "drop b"]);
        fx.git(&["rev-parse", "HEAD"])
    };
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.tip, Tip::Branch);
    assert_eq!(line.branch.as_deref(), Some("feat/x"));
    assert_eq!(line.commit, tip);
    assert_eq!(line.count, Some(2));
    assert_eq!(line.behind_base, Some(0));
    assert_eq!(line.commits.len(), 2);
    let newest = &line.commits[0];
    assert_eq!(newest.hash, tip);
    assert_eq!(newest.subject, "drop b");
    assert_eq!(newest.body, "");
    assert_eq!(newest.author, "Ana");
    assert!(newest.at.is_some());
    assert_eq!(
        newest.files,
        vec![File {
            path: "b.txt".into(),
            change: Change::Deleted
        }]
    );
    let older = &line.commits[1];
    assert_eq!(older.subject, "add b and edit a");
    assert_eq!(older.body, "Because it helps.");
    assert_eq!(older.more_files, 0);
    let mut files = older.files.clone();
    files.sort_by(|left, right| left.path.cmp(&right.path));
    assert_eq!(
        files,
        vec![
            File {
                path: "a.txt".into(),
                change: Change::Modified
            },
            File {
                path: "b.txt".into(),
                change: Change::Added
            },
        ]
    );
}

#[test]
fn the_base_is_named_by_what_origin_head_points_to() {
    let fx = Fixture::new();
    fx.feature();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.base.as_deref(), Some("origin/main"));
}

#[test]
fn a_base_that_origin_head_names_other_than_main_is_used() {
    let fx = Fixture::new();
    fx.git(&["push", "-q", "origin", "main:refs/heads/trunk"]);
    fx.git(&["fetch", "-q", "origin"]);
    fx.git(&["remote", "set-head", "origin", "trunk"]);
    fx.feature();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.base.as_deref(), Some("origin/trunk"));
    assert_eq!(line.count, Some(2));
}

#[test]
fn without_origin_head_the_base_falls_back_to_origin_main() {
    let fx = Fixture::new();
    fx.git(&["remote", "set-head", "origin", "-d"]);
    fx.feature();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.base.as_deref(), Some("origin/main"));
    assert_eq!(line.count, Some(2));
}

#[test]
fn a_branch_that_is_behind_its_base_says_by_how_much() {
    let fx = Fixture::new();
    fx.git(&["switch", "-q", "-c", "feat/x"]);
    fx.commit("b.txt", "b\n", "add b");
    fx.git(&["switch", "-q", "main"]);
    fx.commit("m.txt", "m\n", "on main");
    fx.git(&["push", "-q", "origin", "main"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.behind_base, Some(1));
    assert_eq!(line.count, Some(1));
}

#[test]
fn a_branch_only_on_origin_is_read_from_there() {
    let fx = Fixture::new();
    let tip = fx.feature();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    fx.git(&["switch", "-q", "main"]);
    fx.git(&["branch", "-q", "-D", "feat/x"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.tip, Tip::Remote);
    assert_eq!(line.commit, tip);
    assert_eq!(line.commits.len(), 2);
    assert_eq!(line.upstream, None);
}

#[test]
fn after_a_squash_merge_deleted_the_branch_the_kept_commit_still_reads_its_commits() {
    let fx = Fixture::new();
    let tip = fx.feature();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    fx.git(&["switch", "-q", "main"]);
    fx.git(&["merge", "-q", "--squash", "feat/x"]);
    fx.git(&["commit", "-q", "-m", "squashed"]);
    fx.git(&["push", "-q", "origin", "main"]);
    fx.git(&["push", "-q", "origin", "--delete", "feat/x"]);
    fx.git(&["branch", "-q", "-D", "feat/x"]);
    fx.git(&["fetch", "-q", "--prune"]);
    let line = fx.line(Some("feat/x"), Some(&tip));
    assert_eq!(line.tip, Tip::Commit);
    assert_eq!(line.commit, tip);
    assert_eq!(line.branch.as_deref(), Some("feat/x"));
    assert_eq!(line.count, Some(2));
    assert_eq!(line.behind_base, None);
    assert_eq!(line.upstream, None);
    let subjects: Vec<_> = line
        .commits
        .iter()
        .map(|one| one.subject.as_str())
        .collect();
    assert_eq!(subjects, ["add c", "add b"]);
}

#[test]
fn a_kept_commit_works_without_any_branch_name() {
    let fx = Fixture::new();
    let tip = fx.feature();
    fx.git(&["switch", "-q", "main"]);
    let line = fx.line(None, Some(&tip[..10]));
    assert_eq!(line.tip, Tip::Commit);
    assert_eq!(line.branch, None);
    assert_eq!(line.commit, tip);
}

#[test]
fn a_local_branch_wins_over_the_remote_copy_and_the_kept_commit() {
    let fx = Fixture::new();
    let old = fx.feature();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    let tip = fx.commit("d.txt", "d\n", "add d");
    let line = fx.line(Some("feat/x"), Some(&old));
    assert_eq!(line.tip, Tip::Branch);
    assert_eq!(line.commit, tip);
}

#[test]
fn nothing_found_is_missing() {
    let fx = Fixture::new();
    assert_eq!(fx.read(Some("nope"), None), Reading::Missing);
    assert_eq!(fx.read(None, None), Reading::Missing);
    assert_eq!(
        fx.read(Some("nope"), Some("deadbeefdeadbeef")),
        Reading::Missing
    );
}

#[test]
fn a_folder_that_is_not_a_repo_is_unread() {
    let dir = tempfile::tempdir().unwrap();
    assert_eq!(commits(dir.path(), Some("main"), None), Reading::Unread);
}

#[test]
fn a_branch_ahead_of_its_upstream_says_how_many() {
    let fx = Fixture::new();
    fx.feature();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    fx.commit("d.txt", "d\n", "add d");
    fx.commit("e.txt", "e\n", "add e");
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(
        line.upstream,
        Some(Apart {
            ahead: 2,
            behind: 0
        })
    );
}

#[test]
fn a_branch_behind_its_upstream_says_how_many() {
    let fx = Fixture::new();
    fx.feature();
    fx.commit("d.txt", "d\n", "add d");
    fx.git(&["push", "-q", "origin", "feat/x"]);
    fx.git(&["reset", "-q", "--hard", "HEAD~2"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(
        line.upstream,
        Some(Apart {
            ahead: 0,
            behind: 2
        })
    );
}

#[test]
fn a_branch_that_diverged_from_its_upstream_says_both() {
    let fx = Fixture::new();
    fx.feature();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    fx.git(&["reset", "-q", "--hard", "HEAD~1"]);
    fx.commit("d.txt", "d\n", "add d");
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(
        line.upstream,
        Some(Apart {
            ahead: 1,
            behind: 1
        })
    );
}

#[test]
fn a_branch_never_pushed_has_no_upstream() {
    let fx = Fixture::new();
    fx.feature();
    assert_eq!(fx.line(Some("feat/x"), None).upstream, None);
}

#[test]
fn junk_inputs_are_ignored_and_never_reach_git_as_options() {
    let fx = Fixture::new();
    let tip = fx.feature();
    assert_eq!(fx.read(Some("--all"), None), Reading::Missing);
    assert_eq!(fx.read(Some("a..b"), None), Reading::Missing);
    assert_eq!(fx.read(Some("--all"), Some("zz")), Reading::Missing);
    assert_eq!(fx.read(None, Some("zz")), Reading::Missing);
    assert_eq!(fx.read(None, Some("--all")), Reading::Missing);
    let line = fx.line(Some("a..b"), Some(&tip));
    assert_eq!(line.tip, Tip::Commit);
    assert_eq!(line.branch, None);
}

#[test]
fn the_branch_and_commit_are_trimmed() {
    let fx = Fixture::new();
    let tip = fx.feature();
    assert_eq!(fx.line(Some("  feat/x\n"), None).tip, Tip::Branch);
    let line = fx.line(None, Some(&format!(" {tip} ")));
    assert_eq!(line.tip, Tip::Commit);
}

fn local_repo(first_branch: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    git_in(dir.path(), &["init", "-q", "-b", first_branch]);
    git_in(dir.path(), &["commit", "-q", "--allow-empty", "-m", "one"]);
    git_in(dir.path(), &["switch", "-q", "-c", "feat/x"]);
    git_in(dir.path(), &["commit", "-q", "--allow-empty", "-m", "two"]);
    dir
}

#[test]
fn a_repo_without_any_base_reads_the_tip_with_nothing_counted_and_no_commits() {
    let dir = local_repo("dev");
    let Reading::Read(line) = commits(dir.path(), Some("feat/x"), None) else {
        panic!("expected a line");
    };
    assert_eq!(line.tip, Tip::Branch);
    assert_eq!(line.base, None);
    assert_eq!(line.count, None);
    assert_eq!(line.behind_base, None);
    assert_eq!(line.merged_by, None);
    assert!(line.commits.is_empty());
}

#[test]
fn without_an_origin_the_local_main_is_the_base() {
    let dir = local_repo("main");
    let Reading::Read(line) = commits(dir.path(), Some("feat/x"), None) else {
        panic!("expected a line");
    };
    assert_eq!(line.base.as_deref(), Some("main"));
    assert_eq!(line.count, Some(1));
    assert_eq!(line.behind_base, Some(0));
    assert_eq!(line.commits.len(), 1);
    assert_eq!(line.commits[0].subject, "two");
}

#[test]
fn without_an_origin_or_a_main_the_local_master_is_the_base() {
    let dir = local_repo("master");
    let Reading::Read(line) = commits(dir.path(), Some("feat/x"), None) else {
        panic!("expected a line");
    };
    assert_eq!(line.base.as_deref(), Some("master"));
    assert_eq!(line.count, Some(1));
    assert_eq!(line.commits.len(), 1);
}

#[test]
fn an_origin_base_wins_over_the_local_main() {
    let fx = Fixture::new();
    fx.feature();
    assert_eq!(
        fx.line(Some("feat/x"), None).base.as_deref(),
        Some("origin/main")
    );
}

impl Fixture {
    fn three(&self) -> String {
        self.git(&["switch", "-q", "-c", "feat/x"]);
        self.commit(
            "b.txt", "b
", "add b",
        );
        self.commit(
            "c.txt", "c
", "add c",
        );
        self.commit(
            "d.txt", "d
", "add d",
        )
    }

    fn merged(&self, args: &[&str]) -> String {
        self.git(&["switch", "-q", "main"]);
        let mut all = vec!["merge", "-q"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["feat/x", "-m", "merge feat"]);
        self.git(&all);
        self.git(&["push", "-q", "origin", "main"]);
        self.git(&["rev-parse", "HEAD"])
    }
}

#[test]
fn a_branch_merged_with_a_merge_commit_and_deleted_reads_its_commits_and_the_merge() {
    let fx = Fixture::new();
    let tip = fx.three();
    fx.git(&["push", "-q", "origin", "feat/x"]);
    let merge = fx.merged(&["--no-ff"]);
    fx.git(&["push", "-q", "origin", "--delete", "feat/x"]);
    fx.git(&["branch", "-q", "-D", "feat/x"]);
    fx.git(&["fetch", "-q", "--prune"]);
    let line = fx.line(Some("feat/x"), Some(&tip));
    assert_eq!(line.tip, Tip::Commit);
    assert_eq!(line.merged_by.as_deref(), Some(merge.as_str()));
    assert_eq!(line.count, Some(3));
    let subjects: Vec<_> = line
        .commits
        .iter()
        .map(|one| one.subject.as_str())
        .collect();
    assert_eq!(subjects, ["add d", "add c", "add b"]);
}

#[test]
fn a_merged_branch_still_here_reads_the_same_way() {
    let fx = Fixture::new();
    fx.three();
    let merge = fx.merged(&["--no-ff"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.tip, Tip::Branch);
    assert_eq!(line.merged_by.as_deref(), Some(merge.as_str()));
    assert_eq!(line.count, Some(3));
    assert_eq!(line.commits.len(), 3);
}

#[test]
fn a_fast_forward_merge_has_no_merge_commit_and_no_commits() {
    let fx = Fixture::new();
    fx.three();
    fx.merged(&["--ff-only"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.merged_by, None);
    assert!(line.commits.is_empty());
}

#[test]
fn a_branch_not_merged_has_no_merge() {
    let fx = Fixture::new();
    fx.three();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.merged_by, None);
    assert_eq!(line.count, Some(3));
}

#[test]
fn a_commit_with_more_files_than_the_cap_keeps_the_cap_and_counts_the_rest() {
    let fx = Fixture::new();
    fx.git(&["switch", "-q", "-c", "feat/x"]);
    let total = FILES_AT_MOST + 20;
    for at in 0..total {
        std::fs::write(fx.work.join(format!("f{at:03}.txt")), "x").unwrap();
    }
    fx.git(&["add", "-A"]);
    fx.git(&["commit", "-q", "-m", "many"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.commits.len(), 1);
    assert_eq!(line.commits[0].files.len(), FILES_AT_MOST);
    assert_eq!(line.commits[0].more_files, 20);
}

#[test]
fn more_commits_than_the_cap_lists_the_cap_but_counts_them_all() {
    let fx = Fixture::new();
    let total = COMMITS_AT_MOST + 5;
    let mut stream = String::new();
    for at in 0..total {
        let subject = format!("c{at}");
        let from = if at == 0 {
            "from refs/heads/main
"
        } else {
            ""
        };
        stream.push_str(&format!(
            "commit refs/heads/feat/x
committer Ana <ana@example.com> {} +0000
data {}
{subject}
{from}
",
            1_700_000_000 + at,
            subject.len()
        ));
    }
    let mut child = git_alone()
        .args(["fast-import", "--quiet"])
        .current_dir(&fx.work)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stream.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.commits.len(), COMMITS_AT_MOST);
    assert_eq!(line.count, Some(total as u64));
    assert_eq!(line.commits[0].subject, format!("c{}", total - 1));
}

const HASH: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f9012345678";

fn record(hash: &str, author: &str, at: &str, message: &str, files: &str) -> String {
    format!("\u{1e}{hash}\u{1f}{author}\u{1f}{at}\u{1f}{message}\u{1f}\n{files}")
}

#[test]
fn parsed_reads_each_record_with_its_subject_body_and_files() {
    let said = format!(
        "{}{}",
        record(
            HASH,
            "Ana",
            "2026-01-02T03:04:05+00:00",
            "Subject line\n\nBody text\n",
            "M\0a.txt\0A\0b.txt\0D\0c.txt\0T\0d.txt\0X\0e.txt\0"
        ),
        record(
            "beef1234",
            "Bo",
            "2026-01-01T00:00:00+00:00",
            "Second\n",
            ""
        )
    );
    let got = parsed(&said, false);
    assert_eq!(got.len(), 2);
    assert_eq!(got[0].hash, HASH);
    assert_eq!(got[0].author, "Ana");
    assert_eq!(got[0].subject, "Subject line");
    assert_eq!(got[0].body, "Body text");
    assert_eq!(
        got[0].at,
        Some("2026-01-02T03:04:05Z".parse::<Timestamp>().unwrap())
    );
    let changes: Vec<_> = got[0].files.iter().map(|one| one.change).collect();
    assert_eq!(
        changes,
        [
            Change::Modified,
            Change::Added,
            Change::Deleted,
            Change::TypeChanged,
            Change::Other
        ]
    );
    assert_eq!(got[1].subject, "Second");
    assert!(got[1].files.is_empty());
}

#[test]
fn parsed_drops_the_last_record_when_the_output_was_cut() {
    let said = format!(
        "{}{}",
        record(HASH, "Ana", "2026-01-02T03:04:05+00:00", "One\n", "M\0a\0"),
        record(
            "beef1234",
            "Bo",
            "2026-01-01T00:00:00+00:00",
            "Two\n",
            "M\0b"
        )
    );
    assert_eq!(parsed(&said, true).len(), 1);
    assert_eq!(parsed(&said, true)[0].subject, "One");
    assert_eq!(parsed(&said, false).len(), 2);
    assert!(parsed("", true).is_empty());
}

#[test]
fn parsed_gives_no_date_when_it_is_missing_or_unreadable() {
    let missing = record(HASH, "Ana", "", "One\n", "");
    assert_eq!(parsed(&missing, false)[0].at, None);
    let junk = record(HASH, "Ana", "yesterday", "One\n", "");
    assert_eq!(parsed(&junk, false)[0].at, None);
}

#[test]
fn parsed_skips_a_record_whose_hash_is_not_one() {
    let said = format!(
        "{}{}",
        record(
            "not-a-hash",
            "Ana",
            "2026-01-02T03:04:05+00:00",
            "One\n",
            ""
        ),
        record(HASH, "Bo", "2026-01-02T03:04:05+00:00", "Two\n", "")
    );
    let got = parsed(&said, false);
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].author, "Bo");
}

#[test]
fn parsed_skips_a_record_cut_before_its_message() {
    let said = format!("\u{1e}{HASH}\u{1f}Ana\u{1f}2026-01-02T03:04:05+00:00");
    assert!(parsed(&said, false).is_empty());
}

#[test]
fn parsed_counts_the_files_past_the_cap_without_listing_them() {
    let files: String = (0..FILES_AT_MOST + 3)
        .map(|at| format!("A\0f{at}\0"))
        .collect();
    let said = record(HASH, "Ana", "2026-01-02T03:04:05+00:00", "Many\n", &files);
    let got = parsed(&said, false);
    assert_eq!(got[0].files.len(), FILES_AT_MOST);
    assert_eq!(got[0].more_files, 3);
}

impl Fixture {
    fn other_merged(&self) {
        self.git(&["switch", "-q", "-c", "feat/y"]);
        self.commit(
            "y.txt", "y
", "add y",
        );
        self.git(&["switch", "-q", "main"]);
        self.git(&["merge", "-q", "--no-ff", "feat/y", "-m", "merge y"]);
        self.git(&["push", "-q", "origin", "main"]);
    }
}

#[test]
fn a_branch_merged_as_a_later_parent_of_an_octopus_merge_reads_that_merge() {
    let fx = Fixture::new();
    fx.git(&["switch", "-q", "-c", "feat/y"]);
    fx.commit("y.txt", "y\n", "add y");
    fx.git(&["switch", "-q", "main"]);
    fx.three();
    fx.git(&["switch", "-q", "main"]);
    fx.git(&[
        "merge", "-q", "--no-ff", "feat/y", "feat/x", "-m", "octopus",
    ]);
    fx.git(&["push", "-q", "origin", "main"]);
    let merge = fx.git(&["rev-parse", "HEAD"]);
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.merged_by.as_deref(), Some(merge.as_str()));
    assert_eq!(line.count, Some(3));
}

#[test]
fn the_merge_of_another_branch_is_not_taken_for_the_merge_of_one_already_fast_forwarded() {
    let fx = Fixture::new();
    fx.three();
    fx.merged(&["--ff-only"]);
    fx.other_merged();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.merged_by, None);
    assert_eq!(line.count, Some(0));
    assert!(line.commits.is_empty());
}

#[test]
fn the_merge_of_another_branch_is_not_taken_for_the_merge_of_one_with_no_commits_of_its_own() {
    let fx = Fixture::new();
    fx.git(&["switch", "-q", "-c", "feat/x"]);
    fx.git(&["switch", "-q", "main"]);
    fx.other_merged();
    let line = fx.line(Some("feat/x"), None);
    assert_eq!(line.merged_by, None);
    assert_eq!(line.count, Some(0));
    assert!(line.commits.is_empty());
}
