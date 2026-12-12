use super::*;
use tisty_core::event::DeviceId;
use tisty_core::model::RecordStage;
use ulid::Ulid;

fn standing_of(said: Said) -> Standing {
    Standing {
        said,
        dirty_in: None,
    }
}

// A folder whose origin names the repo, so it is found; it holds no repository git could read.
fn reader(cache: &std::path::Path) -> Reader {
    let folder = cache.join("known");
    std::fs::create_dir_all(folder.join(".git")).unwrap();
    std::fs::write(
        folder.join(".git").join("config"),
        "[remote \"origin\"]\n\turl = https://github.com/o/r.git\n",
    )
    .unwrap();
    tisty_core::local_git::remember(cache, "github.com/o/r", &folder).unwrap();
    unknown_reader(cache)
}

fn unknown_reader(cache: &std::path::Path) -> Reader {
    Reader {
        cache: cache.to_path_buf(),
        deadline: Instant::now() + Duration::from_secs(20),
        left: RECORDS_READ,
    }
}

fn pr(repo: Option<&str>, branch: Option<&str>, stage: RecordStage) -> Record {
    Record {
        id: Ulid::generate(),
        step: None,
        kind: RecordKind::Pr,
        title: "A pull request".into(),
        url: None,
        stage,
        why: None,
        repo: repo.map(str::to_string),
        branch: branch.map(str::to_string),
        commit: None,
        at: jiff::Timestamp::now(),
        by: DeviceId("dev_me".into()),
        via: None,
    }
}

fn asked(repo: &str, branch: &str) -> Asked {
    Asked {
        repo: Some(repo.into()),
        branch: Some(branch.into()),
        ..Asked::default()
    }
}

#[test]
fn each_said_has_its_words_and_its_kept_form() {
    let cases = [
        (
            Said::NotPushed(2),
            "on this computer: 2 commit(s) not pushed",
            json!({ "said": "not_pushed", "commits": 2 }),
        ),
        (
            Said::Merged,
            "merged into main",
            json!({ "said": "merged" }),
        ),
        (
            Said::Gone,
            "gone from the remote: probably merged or closed",
            json!({ "said": "gone" }),
        ),
        (Said::Pushed, "pushed", json!({ "said": "pushed" })),
        (
            Said::Renamed("feat/y".into()),
            "the branch is now named feat/y",
            json!({ "said": "renamed", "branch": "feat/y" }),
        ),
        (
            Said::Unchecked,
            "not checked",
            json!({ "said": "unchecked" }),
        ),
    ];
    for (said, words, kept_as) in cases {
        let read = standing_of(said.clone());
        assert_eq!(label(&read), words, "{said:?}");
        assert_eq!(kept(&read), kept_as, "{said:?}");
    }
}

#[test]
fn a_dirty_worktree_is_added_to_the_label_and_to_what_is_kept() {
    let read = Standing {
        said: Said::Pushed,
        dirty_in: Some(PathBuf::from("wt")),
    };
    assert_eq!(
        label(&read),
        "pushed; uncommitted changes in the worktree wt"
    );
    assert_eq!(kept(&read)["dirty_in"], "wt");
}

#[test]
fn only_unpushed_commits_or_a_dirty_worktree_are_left_here() {
    for said in [Said::Merged, Said::Gone, Said::Pushed, Said::Unchecked] {
        assert!(!left_here(&standing_of(said)));
    }
    assert!(left_here(&standing_of(Said::NotPushed(1))));
    assert!(left_here(&Standing {
        said: Said::Pushed,
        dirty_in: Some(PathBuf::from("wt")),
    }));
}

#[test]
fn a_record_without_a_repo_or_a_url_is_not_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    assert!(
        reader
            .record(&pr(None, Some("feat/x"), RecordStage::Open))
            .is_none()
    );
    assert!(reader.read(&Asked::default()).is_none());
    assert_eq!(reader.left, RECORDS_READ, "nothing was spent on them");
}

#[test]
fn a_repo_with_nothing_to_look_at_is_not_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let nothing = Asked {
        repo: Some("github.com/o/r".into()),
        ..Asked::default()
    };
    assert!(reader.read(&nothing).is_none());
}

#[test]
fn only_open_pull_request_records_are_read() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let merged = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Merged);
    assert!(reader.record(&merged).is_none());
    let mut issue = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    issue.kind = RecordKind::Issue;
    assert!(reader.record(&issue).is_none());
    let open = pr(Some("github.com/o/r"), Some("feat/x"), RecordStage::Open);
    assert!(reader.record(&open).is_some());
}

#[test]
fn a_repo_whose_folder_is_unknown_gets_no_label() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = unknown_reader(cache.path());
    assert!(reader.read(&asked("github.com/o/r", "feat/x")).is_none());
    assert_eq!(reader.left, RECORDS_READ);
}

#[test]
fn a_known_folder_git_cannot_read_is_unchecked() {
    let cache = tempfile::tempdir().unwrap();
    let read = reader(cache.path())
        .read(&asked("github.com/o/r", "feat/x"))
        .unwrap();
    assert_eq!(read.said, Said::Unchecked);
    assert_eq!(read.dirty_in, None);
}

#[test]
fn the_reader_stops_after_three_records() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    for _ in 0..3 {
        assert!(reader.read(&asked("github.com/o/r", "feat/x")).is_some());
    }
    assert!(reader.read(&asked("github.com/o/r", "feat/x")).is_none());
}

#[test]
fn a_reader_past_its_deadline_reads_nothing_but_unchecked() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    reader.deadline = Instant::now();
    std::thread::sleep(Duration::from_millis(5));
    let read = reader.read(&asked("github.com/o/r", "feat/x")).unwrap();
    assert_eq!(read.said, Said::Unchecked);
}

#[test]
fn the_repo_comes_from_the_url_before_the_record_s_own() {
    let cache = tempfile::tempdir().unwrap();
    let mut reader = reader(cache.path());
    let by_url = Asked {
        url: Some("https://github.com/o/r/pull/7".into()),
        ..Asked::default()
    };
    assert_eq!(reader.read(&by_url).unwrap().said, Said::Unchecked);
}

#[test]
fn a_task_warned_once_is_known_as_warned() {
    let task = Ulid::generate();
    assert!(!warned_before(task));
    warned(task);
    assert!(warned_before(task));
    assert!(!warned_before(Ulid::generate()));
}

#[test]
fn added_puts_the_line_in_the_text_the_said_and_the_git_key() {
    let answer = json!({
        "content": [{ "type": "text", "text": "Noted." }],
        "structuredContent": { "said": "Noted." },
    });
    let answer = added(answer, " Git: pushed.", json!({ "said": "pushed" }));
    assert_eq!(answer["content"][0]["text"], "Noted. Git: pushed.");
    assert_eq!(answer["structuredContent"]["said"], "Noted. Git: pushed.");
    assert_eq!(answer["structuredContent"]["git"]["said"], "pushed");
}
