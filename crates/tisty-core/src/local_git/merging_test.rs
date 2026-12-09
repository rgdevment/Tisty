use super::*;

#[test]
fn only_lines_added_after_a_hunk_count_and_the_header_never_does() {
    let diff = "diff --git a/a.rs b/a.rs\nindex 1..2 100644\n--- a/a.rs\n+++ b/a.rs\n@@ -1,0 +2,2 @@\n+let x = 1;\n+   \n";
    let found = added_in(diff);
    assert_eq!(found.len(), 1);
    assert_eq!(
        found.get(&("a.rs".to_string(), "let x = 1;".to_string())),
        Some(&1)
    );
}

use std::process::Command;

// The person's own git config and hooks stay out of the fixtures.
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
            "-c",
            "maintenance.auto=false",
            "-c",
            "gc.auto=0",
        ])
        .args(args)
        .current_dir(at)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {out:?}");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

struct Repo {
    dir: tempfile::TempDir,
}

impl Repo {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        git_in(dir.path(), &["init", "-q", "-b", "main"]);
        let repo = Self { dir };
        repo.commit("a.txt", "one\ntwo\nthree\n", "first");
        repo
    }

    fn git(&self, args: &[&str]) -> String {
        git_in(self.dir.path(), args)
    }

    fn commit(&self, file: &str, text: &str, subject: &str) {
        std::fs::write(self.dir.path().join(file), text).unwrap();
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", subject]);
    }

    fn feature(&self) {
        self.git(&["switch", "-q", "-c", "feat/x"]);
    }

    fn main(&self) {
        self.git(&["switch", "-q", "main"]);
    }

    fn merging(&self, ahead: Option<u64>) -> Merging {
        merging(self.dir.path(), "main", "feat/x", ahead)
    }
}

#[test]
fn a_branch_that_goes_onto_the_base_without_touching_it_is_clean() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("b.txt", "b\n", "add b");
    repo.main();
    repo.commit("d.txt", "d\n", "add d on main");

    let said = repo.merging(Some(1));

    assert_eq!(said.fit, Fit::Clean);
    assert_eq!(said.ahead, Some(1));
    assert_eq!(said.lines, Some(Lines { new: 1, in_base: 0 }));
}

#[test]
fn a_branch_and_a_base_that_change_the_same_line_conflict() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("a.txt", "one\nbranch\nthree\n", "branch edit");
    repo.main();
    repo.commit("a.txt", "one\nmain\nthree\n", "main edit");

    let said = repo.merging(Some(1));

    assert_eq!(said.fit, Fit::Conflicts);
    assert_eq!(said.ahead, Some(1));
}

#[test]
fn a_branch_whose_content_came_into_the_base_by_a_squash_is_already_in() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("b.txt", "b1\nb2\n", "add b");
    repo.commit("c.txt", "c\n", "add c");
    repo.main();
    repo.git(&["merge", "--squash", "feat/x"]);
    repo.git(&["commit", "-q", "-m", "squashed feat"]);

    let said = repo.merging(Some(2));

    assert_eq!(said.fit, Fit::AlreadyIn);
    assert_eq!(said.ahead, Some(2));
    assert_eq!(said.lines, Some(Lines { new: 3, in_base: 3 }));
}

#[test]
fn a_branch_with_no_commits_of_its_own_is_already_in_and_never_asks_git_to_merge() {
    let repo = Repo::new();
    repo.feature();
    repo.main();
    repo.commit("d.txt", "d\n", "main moved on");

    let said = repo.merging(Some(0));

    assert_eq!(said.fit, Fit::AlreadyIn);
    assert_eq!(said.ahead, Some(0));
    assert_eq!(said.lines, None);
}

#[test]
fn lines_already_in_the_base_are_counted_by_file_and_text_and_capped_by_what_the_branch_added() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("b.txt", "x\ny\nz\nz\n", "add b");
    repo.main();
    // two of the three distinct lines, and only one "z" where the branch has two
    repo.commit("b.txt", "x\nz\n", "main has part of it");
    // the same text in another file counts for nothing
    repo.commit("other.txt", "y\n", "other file");

    let said = repo.merging(Some(1));

    assert_eq!(said.lines, Some(Lines { new: 4, in_base: 2 }));
}

#[test]
fn a_tip_that_is_not_there_is_unknown_and_reads_no_lines() {
    let repo = Repo::new();

    let said = merging(repo.dir.path(), "main", "feat/none", Some(1));

    assert_eq!(said.fit, Fit::Unknown);
    assert_eq!(said.ahead, Some(1));
    assert_eq!(said.lines, None);
}

#[test]
fn a_folder_that_is_not_a_repo_is_unknown() {
    let dir = tempfile::tempdir().unwrap();

    let said = merging(dir.path(), "main", "feat/x", None);

    assert_eq!(said.fit, Fit::Unknown);
    assert_eq!(said.ahead, None);
    assert_eq!(said.lines, None);
}

#[test]
fn what_a_merge_commit_says_is_already_in_with_nothing_ahead() {
    let said = Merging::merged();

    assert_eq!(said.fit, Fit::AlreadyIn);
    assert_eq!(said.ahead, Some(0));
    assert_eq!(said.lines, None);
}

#[test]
fn lines_added_are_counted_per_file_and_blank_ones_and_removals_do_not_count() {
    let diff = "diff --git a/a.rs b/a.rs\nindex 1..2 100644\n--- a/a.rs\n+++ b/a.rs\n@@ -1,1 +1,3 @@\n-old\n+same\n+same\n+  \ndiff --git a/b.rs b/b.rs\n--- a/b.rs\n+++ b/b.rs\n@@ -0,0 +1 @@\n+same\n";
    let found = added_in(diff);

    assert_eq!(found.len(), 2);
    assert_eq!(
        found.get(&("a.rs".to_string(), "same".to_string())),
        Some(&2)
    );
    assert_eq!(
        found.get(&("b.rs".to_string(), "same".to_string())),
        Some(&1)
    );
}

// Only a stored object counts: a temporary file git is still writing or removing is no object.
fn is_object(path: &Path) -> bool {
    let named = |one: Option<&std::ffi::OsStr>, long: usize| {
        one.and_then(|it| it.to_str())
            .is_some_and(|it| it.len() == long && it.bytes().all(|b| b.is_ascii_hexdigit()))
    };
    let file = path
        .file_name()
        .and_then(|it| it.to_str())
        .unwrap_or_default();
    (named(path.parent().and_then(Path::file_name), 2) && named(path.file_name(), 38))
        || file.ends_with(".pack")
}

fn objects_in(repo: &Repo) -> usize {
    fn count(at: &Path) -> usize {
        std::fs::read_dir(at)
            .map(|all| {
                all.flatten()
                    .map(|one| {
                        let path = one.path();
                        if path.is_dir() {
                            count(&path)
                        } else {
                            usize::from(is_object(&path))
                        }
                    })
                    .sum()
            })
            .unwrap_or(0)
    }
    count(&repo.dir.path().join(".git").join("objects"))
}

#[test]
fn working_out_a_merge_writes_nothing_into_the_repo() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("b.txt", "b\n", "add b");
    repo.main();
    repo.commit("d.txt", "d\n", "add d on main");
    let before = objects_in(&repo);

    let said = repo.merging(Some(1));

    assert_eq!(said.fit, Fit::Clean);
    assert_eq!(objects_in(&repo), before);
}

#[test]
fn conflicts_and_already_in_are_told_the_same_without_writing_either() {
    let repo = Repo::new();
    repo.feature();
    repo.commit("a.txt", "one\nbranch\nthree\n", "branch edit");
    repo.main();
    repo.commit("a.txt", "one\nmain\nthree\n", "main edit");
    let before = objects_in(&repo);
    assert_eq!(repo.merging(Some(1)).fit, Fit::Conflicts);
    assert_eq!(objects_in(&repo), before);

    let squashed = Repo::new();
    squashed.feature();
    squashed.commit("b.txt", "b\n", "add b");
    squashed.main();
    squashed.git(&["merge", "--squash", "feat/x"]);
    squashed.git(&["commit", "-q", "-m", "squashed"]);
    let before = objects_in(&squashed);
    assert_eq!(squashed.merging(Some(1)).fit, Fit::AlreadyIn);
    assert_eq!(objects_in(&squashed), before);
}

#[test]
fn lines_are_still_counted_when_the_repo_says_diffs_carry_no_prefix() {
    let repo = Repo::new();
    repo.git(&["config", "diff.noprefix", "true"]);
    repo.feature();
    repo.commit(
        "b.txt", "x
y
", "add b",
    );
    repo.main();
    repo.commit(
        "b.txt",
        "x
",
        "main has one",
    );

    let said = repo.merging(Some(1));

    assert_eq!(said.lines, Some(Lines { new: 2, in_base: 1 }));
}

const TEN: &str = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\n";

impl Repo {
    // The marker, outside the repo, only appears if git runs the driver the repo names.
    fn with_driver(&self) -> (tempfile::TempDir, std::path::PathBuf) {
        self.commit(".gitattributes", "* merge=x\n", "name a merge driver");
        let outside = tempfile::tempdir().unwrap();
        let marker = outside.path().join("driver-ran");
        let marker_text = marker.to_str().unwrap().replace('\\', "/");
        self.git(&[
            "config",
            "merge.x.driver",
            &format!("touch '{marker_text}'; exit 1"),
        ]);
        (outside, marker)
    }
}

#[test]
fn a_merge_driver_the_repo_names_is_never_run_when_the_branch_and_base_conflict() {
    let repo = Repo::new();
    let (_outside, marker) = repo.with_driver();
    repo.feature();
    repo.commit("a.txt", "one\nbranch\nthree\n", "branch edit");
    repo.main();
    repo.commit("a.txt", "one\nmain\nthree\n", "main edit");

    let said = repo.merging(Some(1));

    assert!(!marker.exists(), "the merge driver ran");
    assert_eq!(said.fit, Fit::Conflicts);
}

#[test]
fn a_merge_driver_the_repo_names_is_never_run_when_the_merge_would_be_clean() {
    let repo = Repo::new();
    repo.commit("a.txt", TEN, "ten lines");
    let (_outside, marker) = repo.with_driver();
    repo.feature();
    repo.commit("a.txt", &TEN.replacen("l1\n", "branch\n", 1), "branch edit");
    repo.main();
    repo.commit("a.txt", &TEN.replacen("l10\n", "main\n", 1), "main edit");

    let said = repo.merging(Some(1));

    assert!(!marker.exists(), "the merge driver ran");
    assert_eq!(said.fit, Fit::Clean);
}

#[test]
fn a_sha256_repo_is_merged_in_a_scratch_repo_of_its_own_format() {
    let dir = tempfile::tempdir().unwrap();
    git_in(
        dir.path(),
        &["init", "-q", "-b", "main", "--object-format=sha256"],
    );
    let repo = Repo { dir };
    repo.commit("a.txt", TEN, "ten lines");
    repo.feature();
    repo.commit("a.txt", &TEN.replacen("l1\n", "branch\n", 1), "branch edit");
    repo.main();
    repo.commit("a.txt", &TEN.replacen("l10\n", "main\n", 1), "main edit");

    assert_eq!(repo.merging(Some(1)).fit, Fit::Clean);
}

#[test]
fn a_built_in_merge_the_repo_names_in_its_attributes_is_still_used() {
    let repo = Repo::new();
    repo.commit(".gitattributes", "a.txt merge=union\n", "union a");
    repo.feature();
    repo.commit("a.txt", "one\ntwo\nthree\nbranch\n", "branch appends");
    repo.main();
    repo.commit("a.txt", "one\ntwo\nthree\nmain\n", "main appends");

    assert_eq!(repo.merging(Some(1)).fit, Fit::Clean);
}

#[test]
fn a_shallow_clone_still_works_out_the_merge() {
    let repo = Repo::new();
    repo.commit("a.txt", TEN, "ten lines");
    repo.feature();
    repo.commit("a.txt", &TEN.replacen("l1\n", "branch\n", 1), "branch edit");
    repo.main();
    repo.commit("a.txt", &TEN.replacen("l10\n", "main\n", 1), "main edit");
    let outside = tempfile::tempdir().unwrap();
    let path = repo.dir.path().to_str().unwrap().replace('\\', "/");
    let from = format!(
        "file://{}{path}",
        if path.starts_with('/') { "" } else { "/" }
    );
    git_in(
        outside.path(),
        &[
            "clone",
            "-q",
            "--depth=2",
            "--no-single-branch",
            &from,
            "clone",
        ],
    );
    let clone = outside.path().join("clone");
    assert!(clone.join(".git").join("shallow").is_file());

    let said = merging(&clone, "origin/main", "origin/feat/x", Some(1));

    assert_eq!(said.fit, Fit::Clean);
}
