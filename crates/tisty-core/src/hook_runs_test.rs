use super::*;

fn at(text: &str) -> jiff::Timestamp {
    text.parse().unwrap()
}

fn asked(when: jiff::Timestamp) -> Run {
    let mut run = Run::asked(when, "guard.sh", "codex", "before-tool");
    run.timeout_s = 5;
    run
}

fn lines_of(cache: &Path) -> Vec<String> {
    let mut all = Vec::new();
    let Ok(folder) = std::fs::read_dir(cache.join(FOLDER)) else {
        return all;
    };
    for one in folder.flatten() {
        let path = one.path();
        if path.extension().is_some_and(|ext| ext == LINES) {
            all.extend(
                std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .map(str::to_string),
            );
        }
    }
    all
}

fn markers_of(cache: &Path) -> usize {
    std::fs::read_dir(cache.join(FOLDER).join(OPEN))
        .map(|dir| dir.flatten().count())
        .unwrap_or(0)
}

#[test]
fn a_kept_run_is_read_back() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(at("2026-01-01T10:00:00Z"));
    run.outcome = Outcome::Ran;
    kept(cache.path(), &run);
    assert_eq!(
        read(cache.path(), at("2026-01-01T00:00:00Z")),
        vec![run.clone()]
    );
    assert!(read(cache.path(), at("2026-01-02T00:00:00Z")).is_empty());
}

#[test]
fn a_call_that_begins_and_ends_leaves_one_line_and_no_marker() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(jiff::Timestamp::now());
    let open = begin(cache.path(), &run);
    assert!(open.is_some());
    assert_eq!(markers_of(cache.path()), 1);
    run.outcome = Outcome::Ran;
    end(cache.path(), open, &run);
    assert_eq!(markers_of(cache.path()), 0);
    assert_eq!(lines_of(cache.path()).len(), 1);
    let read = read(
        cache.path(),
        run.at
            .checked_sub(jiff::SignedDuration::from_secs(1))
            .unwrap(),
    );
    assert_eq!(read, vec![run]);
}

#[test]
fn a_stale_marker_is_read_as_cut_by_agent() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(at("2020-01-01T00:00:00Z"));
    begin(cache.path(), &run).unwrap();
    let seen = read(cache.path(), at("2019-12-31T00:00:00Z"));
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].id, run.id);
    assert_eq!(seen[0].outcome, Outcome::CutByAgent);
}

#[test]
fn a_stale_marker_swept_becomes_exactly_one_line_even_swept_twice() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(at("2020-01-01T00:00:00Z"));
    begin(cache.path(), &run).unwrap();
    swept(cache.path(), jiff::Timestamp::now());
    swept(cache.path(), jiff::Timestamp::now());
    assert_eq!(markers_of(cache.path()), 0);
    let lines = lines_of(cache.path());
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("cut-by-agent"), "{}", lines[0]);
}

#[test]
fn a_fresh_marker_is_neither_read_nor_swept() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(jiff::Timestamp::now());
    begin(cache.path(), &run).unwrap();
    let since = run
        .at
        .checked_sub(jiff::SignedDuration::from_secs(60))
        .unwrap();
    assert!(read(cache.path(), since).is_empty());
    swept(cache.path(), jiff::Timestamp::now());
    assert_eq!(markers_of(cache.path()), 1);
    assert!(lines_of(cache.path()).is_empty());
}

#[test]
fn a_line_and_a_leftover_marker_with_the_same_id_are_read_once() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(at("2020-01-01T00:00:00Z"));
    begin(cache.path(), &run).unwrap();
    run.outcome = Outcome::TimedOut;
    kept(cache.path(), &run);
    let seen = read(cache.path(), at("2019-12-31T00:00:00Z"));
    assert_eq!(seen.len(), 1);
}

#[test]
fn an_unreadable_line_is_skipped() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(at("2020-01-01T00:00:00Z"));
    kept(cache.path(), &run);
    let file = cache.path().join(FOLDER).join("2020-01-01.jsonl");
    let mut text = std::fs::read_to_string(&file).unwrap();
    text.push_str("this is not json\n{\"v\":1}\n");
    std::fs::write(&file, text).unwrap();
    let seen = read(cache.path(), at("2019-12-31T00:00:00Z"));
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].id, run.id);
}

#[test]
fn day_files_older_than_thirty_days_are_pruned_when_a_new_day_starts() {
    let cache = tempfile::tempdir().unwrap();
    kept(cache.path(), &asked(at("2026-01-01T10:00:00Z")));
    kept(cache.path(), &asked(at("2026-01-25T10:00:00Z")));
    let folder = cache.path().join(FOLDER);
    assert!(folder.join("2026-01-01.jsonl").exists());
    kept(cache.path(), &asked(at("2026-02-20T10:00:00Z")));
    assert!(!folder.join("2026-01-01.jsonl").exists());
    assert!(folder.join("2026-01-25.jsonl").exists());
    kept(cache.path(), &asked(at("2026-03-01T10:00:00Z")));
    assert!(!folder.join("2026-01-25.jsonl").exists());
    assert!(!folder.join("2026-01-01.jsonl").exists());
    assert!(folder.join("2026-02-20.jsonl").exists());
    assert!(folder.join("2026-03-01.jsonl").exists());
}

#[test]
fn the_tool_keeps_only_name_characters_and_at_most_sixty_four() {
    let run = asked(at("2026-01-01T00:00:00Z"));
    let said = run.clone().with_tool(Some("mcp__a b/c\"d;e\n.f:g@h-i"));
    assert_eq!(said.tool.as_deref(), Some("mcp__abcde.f:g@h-i"));
    let long = "x".repeat(200);
    assert_eq!(run.clone().with_tool(Some(&long)).tool.unwrap().len(), 64);
    assert_eq!(run.clone().with_tool(Some("   /;")).tool, None);
    assert_eq!(run.with_tool(None).tool, None);
}

#[test]
fn only_ran_is_checked() {
    assert!(!Outcome::Ran.unchecked());
    for one in [
        Outcome::Failed,
        Outcome::TimedOut,
        Outcome::CutByAgent,
        Outcome::Changed,
        Outcome::Unregistered,
        Outcome::NotAllowed,
        Outcome::NoInterpreter,
        Outcome::NotStarted,
        Outcome::DistroUnread,
        Outcome::TurnedOff,
    ] {
        assert!(one.unchecked(), "{}", one.word());
    }
}

#[test]
fn a_version_is_the_first_twelve_safe_characters_of_a_print() {
    assert_eq!(
        version_of("0123456789abcdef0123").as_deref(),
        Some("0123456789ab")
    );
    assert_eq!(version_of("ab").as_deref(), Some("ab"));
    assert_eq!(version_of("a b/c\"d\n").as_deref(), Some("abcd"));
}

#[test]
fn a_print_with_nothing_safe_in_it_gives_no_version() {
    assert_eq!(version_of(""), None);
    assert_eq!(version_of(" /\"\n"), None);
}

#[test]
fn a_line_kept_before_runs_said_their_version_is_still_read() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(jiff::Timestamp::now());
    let mut line = serde_json::to_value(&run).unwrap();
    assert!(line.as_object_mut().unwrap().remove("version").is_none());
    let folder = cache.path().join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("old.{LINES}")), format!("{line}\n")).unwrap();
    let since = run
        .at
        .checked_sub(jiff::SignedDuration::from_secs(1))
        .unwrap();
    let read = read(cache.path(), since);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].id, run.id);
    assert_eq!(read[0].version, None);
}

#[test]
fn a_line_kept_before_acted_and_spoke_were_said_is_still_read() {
    let cache = tempfile::tempdir().unwrap();
    let run = asked(jiff::Timestamp::now());
    let mut line = serde_json::to_value(&run).unwrap();
    for key in ["acted", "spoke", "script_ms"] {
        assert!(line.as_object_mut().unwrap().remove(key).is_none());
    }
    let folder = cache.path().join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join(format!("old.{LINES}")), format!("{line}\n")).unwrap();
    let since = run
        .at
        .checked_sub(jiff::SignedDuration::from_secs(1))
        .unwrap();
    let read = read(cache.path(), since);
    assert_eq!(read.len(), 1);
    assert_eq!(read[0].acted, None);
    assert_eq!(read[0].spoke, None);
    assert_eq!(read[0].script_ms, None);
}

#[test]
fn acted_spoke_and_script_time_go_into_their_line_and_come_back() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(jiff::Timestamp::now());
    run.outcome = Outcome::Ran;
    run.acted = Some(true);
    run.spoke = Some(false);
    run.script_ms = Some(42);
    kept(cache.path(), &run);
    let line = &lines_of(cache.path())[0];
    assert!(line.contains("\"acted\":true"), "{line}");
    assert!(line.contains("\"spoke\":false"), "{line}");
    assert!(line.contains("\"script_ms\":42"), "{line}");
    let since = run
        .at
        .checked_sub(jiff::SignedDuration::from_secs(1))
        .unwrap();
    assert_eq!(read(cache.path(), since), vec![run]);
}

#[test]
fn without_acted_spoke_or_script_time_their_keys_are_left_out_of_the_line() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(jiff::Timestamp::now());
    run.outcome = Outcome::Ran;
    kept(cache.path(), &run);
    let line = &lines_of(cache.path())[0];
    for key in ["acted", "spoke", "script_ms"] {
        assert!(!line.contains(key), "{line}");
    }
}

#[test]
fn a_version_goes_into_its_line_and_comes_back() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(jiff::Timestamp::now());
    run.outcome = Outcome::Ran;
    run.version = version_of("abcdef0123456789");
    kept(cache.path(), &run);
    assert!(lines_of(cache.path())[0].contains("\"version\":\"abcdef012345\""));
    let since = run
        .at
        .checked_sub(jiff::SignedDuration::from_secs(1))
        .unwrap();
    assert_eq!(read(cache.path(), since), vec![run]);
}

#[test]
fn a_run_without_a_version_leaves_no_version_in_its_line() {
    let cache = tempfile::tempdir().unwrap();
    let mut run = asked(jiff::Timestamp::now());
    run.outcome = Outcome::Ran;
    kept(cache.path(), &run);
    assert!(!lines_of(cache.path())[0].contains("version\""));
}
