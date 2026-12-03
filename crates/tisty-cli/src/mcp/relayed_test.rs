use jiff::Timestamp;
use tisty_core::State;
use tisty_core::relay::record::{Row, Upstream};

use super::*;

fn at(text: &str) -> Timestamp {
    text.parse().unwrap()
}

fn row() -> Row {
    Row {
        repo: "0123456789abcdef".into(),
        branch: Some("feat/x".into()),
        commit: Some("a1b2c3d".into()),
        uncommitted: 0,
        ahead: 0,
        behind: 0,
        upstream: Upstream::Set,
        client: Some("claude-code".into()),
        task: None,
        checked: at("2026-12-01T12:00:00Z"),
        last: at("2026-12-01T12:00:00Z"),
        ended: Some(at("2026-12-01T12:00:00Z")),
    }
}

fn relayed(row: Row) -> Relayed {
    Relayed {
        by: "dev-b".into(),
        row,
        more: 0,
        here_has: None,
        here_branch: None,
        here_commit: None,
    }
}

fn first(relayed: &Relayed) -> String {
    said(&State::default(), relayed).remove(0)
}

#[test]
fn a_clean_branch_in_step_says_nothing_uncommitted_and_nothing_to_push() {
    let line = first(&relayed(row()));
    assert!(line.starts_with("On another computer at "), "{line}");
    assert!(
        line.contains("Claude Code left feat/x at a1b2c3d: nothing uncommitted, nothing to push."),
        "{line}"
    );
}

#[test]
fn files_commits_and_what_is_behind_are_counted_in_words() {
    let mut one = row();
    one.uncommitted = 1;
    one.ahead = 1;
    assert!(first(&relayed(one.clone())).contains("1 file uncommitted, 1 commit not pushed"));
    one.uncommitted = 4;
    one.ahead = 3;
    one.behind = 2;
    let line = first(&relayed(one));
    assert!(
        line.contains(
            "4 files uncommitted, 3 commits not pushed, 2 behind its upstream at its last fetch"
        ),
        "{line}"
    );
}

#[test]
fn an_upstream_that_is_gone_or_never_set_is_said() {
    let mut one = row();
    one.upstream = Upstream::None;
    assert!(first(&relayed(one.clone())).contains("no upstream set"));
    one.ahead = 1;
    assert!(
        first(&relayed(one.clone()))
            .contains("no upstream set, 1 commit not on the remote's main branch")
    );
    one.ahead = 3;
    assert!(
        first(&relayed(one.clone()))
            .contains("no upstream set, 3 commits not on the remote's main branch")
    );
    one.ahead = 0;
    one.upstream = Upstream::Gone;
    assert!(first(&relayed(one)).contains("its upstream was gone"));
}

#[test]
fn a_detached_head_and_a_repo_without_commits_are_said() {
    let mut one = row();
    one.branch = None;
    assert!(first(&relayed(one.clone())).contains("left a detached HEAD at a1b2c3d"));
    one.commit = None;
    assert!(first(&relayed(one.clone())).contains("a repository with no commits yet"));
    one.branch = Some("main".into());
    assert!(first(&relayed(one)).contains("main, no commits yet"));
}

#[test]
fn an_open_turn_and_a_late_last_word_are_told() {
    let mut one = row();
    one.ended = None;
    one.last = at("2026-12-01T12:10:00Z");
    let line = first(&relayed(one));
    assert!(
        line.contains("; its git figures were counted at "),
        "{line}"
    );
    assert!(!line.contains("edits went on until"), "{line}");
    assert!(
        line.contains("its turn had not ended when last heard."),
        "{line}"
    );
}

#[test]
fn an_agent_that_is_unknown_is_just_an_agent_and_more_rows_are_counted() {
    let mut one = row();
    one.client = None;
    let mut told = relayed(one);
    told.more = 2;
    let line = first(&told);
    assert!(line.contains("an agent left"), "{line}");
    assert!(
        line.contains("Tisty holds 2 more for this repository"),
        "{line}"
    );
}

#[test]
fn a_long_branch_name_is_clipped() {
    let mut one = row();
    one.branch = Some("b".repeat(80));
    let line = first(&relayed(one));
    assert!(line.contains(&format!("{}…", "b".repeat(48))), "{line}");
    assert!(!line.contains(&"b".repeat(49)));
}

#[test]
fn the_here_line_says_same_other_or_missing() {
    let mut told = relayed(row());
    told.here_has = Some(true);
    told.here_branch = Some("feat/x".into());
    told.here_commit = Some("a1b2c3d".into());
    told.row.uncommitted = 1;
    let lines = said(&State::default(), &told);
    assert_eq!(lines[1], "Here: the same branch and commit.");

    told.here_branch = Some("main".into());
    told.here_commit = Some("ffffffff".into());
    assert_eq!(
        said(&State::default(), &told)[1],
        "Here: on main at ffffffff; this computer has a1b2c3d too."
    );

    told.here_has = Some(false);
    assert_eq!(
        said(&State::default(), &told)[1],
        "Here: this computer does not have a1b2c3d."
    );
}

#[test]
fn no_here_line_when_it_cannot_be_known() {
    let mut told = relayed(row());
    told.here_has = None;
    assert_eq!(said(&State::default(), &told).len(), 1);
    told.row.commit = None;
    told.here_has = Some(true);
    assert_eq!(said(&State::default(), &told).len(), 1);
}

type Change = Box<dyn Fn(&mut Relayed)>;

fn here_same() -> Relayed {
    let mut told = relayed(row());
    told.here_has = Some(true);
    told.here_branch = Some("feat/x".into());
    told.here_commit = Some("a1b2c3d".into());
    told
}

#[test]
fn a_settled_state_says_nothing_at_all() {
    assert!(said(&State::default(), &here_same()).is_empty());
}

#[test]
fn each_condition_of_the_silence_alone_brings_the_lines_back() {
    let broken: Vec<Change> = vec![
        Box::new(|r| r.more = 1),
        Box::new(|r| r.here_has = None),
        Box::new(|r| r.here_has = Some(false)),
        Box::new(|r| r.here_branch = Some("main".into())),
        Box::new(|r| r.here_commit = Some("ffffffff".into())),
        Box::new(|r| r.row.uncommitted = 1),
        Box::new(|r| r.row.upstream = Upstream::None),
        Box::new(|r| r.row.upstream = Upstream::Gone),
        Box::new(|r| r.row.ahead = 1),
        Box::new(|r| r.row.behind = 1),
        Box::new(|r| r.row.ended = None),
    ];
    for (n, change) in broken.iter().enumerate() {
        let mut told = here_same();
        change(&mut told);
        assert!(!said(&State::default(), &told).is_empty(), "condition {n}");
    }
}

#[test]
fn a_detached_same_commit_is_said_as_detached_when_something_else_is_unsettled() {
    let mut told = here_same();
    told.row.branch = None;
    told.here_branch = None;
    told.row.uncommitted = 2;
    assert_eq!(
        said(&State::default(), &told)[1],
        "Here: the same commit, detached."
    );
}

#[test]
fn a_folder_without_commits_is_told_with_the_branch_it_is_on() {
    let mut told = here_same();
    told.here_commit = None;
    told.here_branch = Some("main".into());
    assert_eq!(
        said(&State::default(), &told)[1],
        "Here: on main, no commits yet; this computer has a1b2c3d too."
    );
}

#[test]
fn a_git_that_failed_here_leaves_no_here_line() {
    let mut told = here_same();
    told.here_has = None;
    told.here_branch = None;
    told.here_commit = None;
    assert_eq!(said(&State::default(), &told).len(), 1);
}
