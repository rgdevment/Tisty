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

fn day_files(cache: &Path) -> Vec<PathBuf> {
    let mut days: Vec<PathBuf> = std::fs::read_dir(cache.join(FOLDER))
        .unwrap()
        .flatten()
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == LINES))
        .collect();
    days.sort();
    days
}

fn varied(when: jiff::Timestamp, n: u64) -> Vec<Run> {
    let hooks = ["guard.sh", "fmt.sh", "audit.py"];
    let outcomes = [
        (Outcome::Ran, Some(0)),
        (Outcome::Ran, Some(2)),
        (Outcome::Failed, Some(1)),
        (Outcome::TimedOut, None),
        (Outcome::NotAllowed, None),
        (Outcome::CutByAgent, None),
    ];
    (0..4u64)
        .map(|i| {
            let k = usize::try_from(n + i).unwrap();
            let (outcome, code) = outcomes[k % outcomes.len()];
            let at = when
                .checked_add(jiff::SignedDuration::from_nanos(
                    i64::try_from(i * 3_600_000_000_123 + n * 7 + 1).unwrap(),
                ))
                .unwrap();
            let mut run = Run::asked(at, hooks[k % hooks.len()], "codex", "before-tool")
                .with_tool(["Bash", "Edit", "Read"].get(k % 4).copied());
            run.outcome = outcome;
            run.code = code;
            run.took_ms = Some(10 + n * 13 + i * 101);
            run.timeout_s = [5, 10, 30][k % 3];
            run.version = (k % 2 == 0).then(|| version_of("abcdef0123456789").unwrap());
            run.acted = (k % 3 == 0).then_some(k % 2 == 0);
            run.spoke = (k % 3 == 0).then_some(k % 5 == 0);
            run.script_ms = (k % 2 == 1).then_some(3 + n);
            run.distro = (k % 4 == 1).then(|| "Ubuntu".to_string());
            run
        })
        .collect()
}

fn append_raw(cache: &Path, day: &str, text: &str) {
    let path = cache.join(FOLDER).join(format!("{day}.{LINES}"));
    let mut file = std::fs::OpenOptions::new().append(true).open(path).unwrap();
    file.write_all(text.as_bytes()).unwrap();
}

fn serial_read(cache: &Path, since: jiff::Timestamp) -> Vec<Run> {
    let days = day_files(cache);
    let mut runs: Vec<Run> = days
        .iter()
        .filter_map(|day| std::fs::read_to_string(day).ok())
        .flat_map(|text| {
            text.lines()
                .filter_map(|line| serde_json::from_str::<Run>(line).ok())
                .collect::<Vec<_>>()
        })
        .filter(|run| run.at >= since)
        .collect();
    runs.sort_by(|one, other| one.at.cmp(&other.at).then(one.id.cmp(&other.id)));
    runs.dedup_by(|one, other| one.id == other.id);
    runs
}

#[test]
fn the_meter_is_the_same_read_in_parallel_as_in_serial() {
    let cache = tempfile::tempdir().unwrap();
    let now = at("2026-06-30T12:00:00Z");
    let since = now
        .checked_sub(jiff::SignedDuration::from_hours(30 * 24))
        .unwrap();
    let mut good = Vec::new();
    for (n, back) in [29, 26, 22, 19, 15, 12, 9, 6, 3, 1].into_iter().enumerate() {
        let when = now
            .checked_sub(jiff::SignedDuration::from_hours(back * 24))
            .unwrap();
        for run in varied(when, u64::try_from(n).unwrap()) {
            assert!(kept(cache.path(), &run));
            good.push(run);
        }
    }
    let corrupt_day = day_file(good[8].at).replace(".jsonl", "");
    append_raw(cache.path(), &corrupt_day, "not json\n");
    let half_run = asked(good[20].at);
    let half_day = day_file(good[20].at).replace(".jsonl", "");
    let whole = serde_json::to_string(&half_run).unwrap();
    append_raw(cache.path(), &half_day, &whole[..whole.len() / 2]);

    let parallel = read(cache.path(), since);
    let serial = serial_read(cache.path(), since);
    assert_eq!(parallel, serial);
    assert_eq!(parallel.len(), good.len());
    assert!(parallel.iter().all(|run| run.id != half_run.id));
    for run in &good {
        assert!(parallel.contains(run));
    }
    let one = serde_json::to_string(&crate::hook_meter::measured(&parallel, now)).unwrap();
    let other = serde_json::to_string(&crate::hook_meter::measured(&serial, now)).unwrap();
    assert!(!one.is_empty() && one != "[]");
    assert_eq!(one, other);
}

#[test]
fn a_day_that_is_not_utf8_gives_no_runs_and_the_others_still_come() {
    let cache = tempfile::tempdir().unwrap();
    let first = asked(at("2026-03-01T10:00:00Z"));
    let last = asked(at("2026-03-03T10:00:00Z"));
    kept(cache.path(), &first);
    kept(cache.path(), &last);
    std::fs::write(
        cache.path().join(FOLDER).join("2026-03-02.jsonl"),
        [0xff, 0xfe, b'\n', 0xc3, 0x28, b'\n'],
    )
    .unwrap();
    let seen = read(cache.path(), at("2026-03-01T00:00:00Z"));
    assert_eq!(seen, vec![first, last]);
}

#[test]
fn days_read_in_parallel_keep_the_order_given() {
    let cache = tempfile::tempdir().unwrap();
    let early = asked(at("2026-03-01T10:00:00Z"));
    let middle = asked(at("2026-03-02T10:00:00Z"));
    let late = asked(at("2026-03-03T10:00:00Z"));
    for run in [&early, &middle, &late] {
        kept(cache.path(), run);
    }
    let mut days = day_files(cache.path());
    let ids = |days: &[PathBuf]| -> Vec<String> {
        in_parallel(days, |day| day_runs(day).unwrap_or_default())
            .into_iter()
            .flatten()
            .map(|run| run.id)
            .collect()
    };
    assert_eq!(
        ids(&days),
        vec![early.id.clone(), middle.id.clone(), late.id.clone()]
    );
    days.reverse();
    assert_eq!(ids(&days), vec![late.id, middle.id, early.id]);
}

#[derive(Debug, PartialEq)]
struct Row {
    at: jiff::Timestamp,
    hook: String,
    agent: String,
    event: String,
    tool: Option<String>,
    distro: Option<String>,
    version: Option<String>,
    outcome: Outcome,
    code: Option<i32>,
    took_ms: Option<u64>,
    timeout_s: u32,
    published: Option<bool>,
    acted: Option<bool>,
    spoke: Option<bool>,
}

fn rows_of_calls(calls: &Calls) -> Vec<Row> {
    calls
        .iter()
        .map(|call| Row {
            at: call.at(),
            hook: call.hook().to_string(),
            agent: call.agent().to_string(),
            event: call.event().to_string(),
            tool: call.tool().map(str::to_string),
            distro: call.distro().map(str::to_string),
            version: call.version().map(str::to_string),
            outcome: call.outcome(),
            code: call.code(),
            took_ms: call.took_ms(),
            timeout_s: call.timeout_s(),
            published: call.published(),
            acted: call.acted(),
            spoke: call.spoke(),
        })
        .collect()
}

fn rows_of_runs(runs: &[Run]) -> Vec<Row> {
    runs.iter()
        .map(|run| Row {
            at: run.at,
            hook: run.hook.clone(),
            agent: run.agent.clone(),
            event: run.event.clone(),
            tool: run.tool.clone(),
            distro: run.distro.clone(),
            version: run.version.clone(),
            outcome: run.outcome,
            code: run.code,
            took_ms: run.took_ms,
            timeout_s: run.timeout_s,
            published: run.published,
            acted: run.acted,
            spoke: run.spoke,
        })
        .collect()
}

fn same_calls_and_runs(cache: &Path, since: jiff::Timestamp) -> usize {
    let calls = rows_of_calls(&read_calls(cache, since));
    let runs = rows_of_runs(&read(cache, since));
    assert_eq!(calls, runs);
    calls.len()
}

fn columns_files(cache: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(cache.join(FOLDER))
        .unwrap()
        .flatten()
        .map(|one| one.path())
        .filter(|one| one.extension().is_some_and(|ext| ext == COLUMNS))
        .collect();
    files.sort();
    files
}

fn kept_all(cache: &Path, runs: &[Run]) {
    for run in runs {
        assert!(kept(cache, run));
    }
}

fn length_of(day: &Path) -> u64 {
    std::fs::metadata(day).unwrap().len()
}

#[test]
fn a_closed_day_read_for_calls_leaves_columns_beside_its_lines() {
    let cache = tempfile::tempdir().unwrap();
    kept_all(cache.path(), &varied(at("2026-03-01T10:00:00Z"), 1));
    let day = cache.path().join(FOLDER).join("2026-03-01.jsonl");
    assert!(columns_files(cache.path()).is_empty());
    assert_eq!(
        read_calls(cache.path(), at("2026-02-28T00:00:00Z")).len(),
        4
    );
    let files = columns_files(cache.path());
    assert_eq!(files, vec![columns_of(&day)]);
    let bytes = std::fs::read(&files[0]).unwrap();
    assert_eq!(
        columns::read(&bytes, length_of(&day)).map(|calls| calls.len()),
        Some(4)
    );
}

#[test]
fn a_day_dated_today_never_gets_columns() {
    let cache = tempfile::tempdir().unwrap();
    let now = jiff::Timestamp::now();
    kept_all(cache.path(), &varied(now, 2));
    let since = now
        .checked_sub(jiff::SignedDuration::from_secs(60))
        .unwrap();
    assert_eq!(read_calls(cache.path(), since).len(), 4);
    assert_eq!(read_calls(cache.path(), since).len(), 4);
    assert!(columns_files(cache.path()).is_empty());
}

fn several_days(cache: &Path) -> jiff::Timestamp {
    kept_all(cache, &varied(jiff::Timestamp::now(), 9));
    for (n, day) in ["2026-03-01", "2026-03-02", "2026-03-05"]
        .into_iter()
        .enumerate()
    {
        kept_all(
            cache,
            &varied(at(&format!("{day}T10:00:00Z")), u64::try_from(n).unwrap()),
        );
    }
    let tie = at("2026-03-02T23:00:00Z");
    let mut first = asked(tie);
    first.outcome = Outcome::Ran;
    first.distro = Some("Debian".to_string());
    let mut second = asked(tie);
    second.outcome = Outcome::Failed;
    second.code = Some(7);
    second.published = Some(true);
    second.acted = Some(true);
    second.spoke = Some(true);
    kept_all(cache, &[first, second]);
    at("2026-02-28T00:00:00Z")
}

#[test]
fn calls_equal_the_runs_on_the_first_read_that_writes_columns_and_on_the_second_that_reads_them() {
    let cache = tempfile::tempdir().unwrap();
    let since = several_days(cache.path());
    let first = same_calls_and_runs(cache.path(), since);
    assert_eq!(first, 18);
    assert_eq!(columns_files(cache.path()).len(), 3);
    assert_eq!(same_calls_and_runs(cache.path(), since), first);
    let later = at("2026-03-02T12:00:00Z");
    assert!(same_calls_and_runs(cache.path(), later) < first);
}

#[test]
fn an_overdue_marker_is_in_the_calls_as_it_is_in_the_runs() {
    let cache = tempfile::tempdir().unwrap();
    let since = several_days(cache.path());
    let marker = asked(at("2026-03-03T08:00:00Z"));
    begin(cache.path(), &marker).unwrap();
    let total = same_calls_and_runs(cache.path(), since);
    assert_eq!(same_calls_and_runs(cache.path(), since), total);
    assert_eq!(total, 19);
    assert!(
        read_calls(cache.path(), since)
            .iter()
            .any(|call| call.at() == marker.at && call.outcome() == Outcome::CutByAgent)
    );
}

#[test]
fn an_overdue_marker_that_is_also_a_line_is_in_the_calls_once() {
    let cache = tempfile::tempdir().unwrap();
    let since = several_days(cache.path());
    let mut run = asked(at("2026-03-02T08:00:00Z"));
    begin(cache.path(), &run).unwrap();
    run.outcome = Outcome::TimedOut;
    kept(cache.path(), &run);
    let total = same_calls_and_runs(cache.path(), since);
    assert_eq!(total, 19);
    assert_eq!(same_calls_and_runs(cache.path(), since), total);
    let seen = read_calls(cache.path(), since);
    let same: Vec<_> = seen.iter().filter(|call| call.at() == run.at).collect();
    assert_eq!(same.len(), 1);
    assert_eq!(same[0].outcome(), Outcome::TimedOut);
}

#[test]
fn a_line_added_late_to_a_compacted_day_shows_up_and_rewrites_the_columns() {
    let cache = tempfile::tempdir().unwrap();
    let first = asked(at("2026-03-01T10:00:00Z"));
    kept(cache.path(), &first);
    let since = at("2026-02-28T00:00:00Z");
    assert_eq!(read_calls(cache.path(), since).len(), 1);
    let day = cache.path().join(FOLDER).join("2026-03-01.jsonl");
    let cols = columns_of(&day);
    let before = std::fs::read(&cols).unwrap();
    assert!(columns::read(&before, length_of(&day)).is_some());
    let mut late = asked(at("2026-03-01T09:00:00Z"));
    late.outcome = Outcome::Failed;
    kept(cache.path(), &late);
    assert_eq!(same_calls_and_runs(cache.path(), since), 2);
    let now = std::fs::read(&cols).unwrap();
    assert_ne!(now, before);
    assert!(columns::read(&now, length_of(&day)).is_some_and(|calls| calls.len() == 2));
    assert!(columns::read(&now, u64::try_from(before.len()).unwrap()).is_none());
    assert_eq!(same_calls_and_runs(cache.path(), since), 2);
}

type Breaker = fn(&[u8]) -> Vec<u8>;

#[test]
fn damaged_columns_are_ignored_and_replaced_by_good_ones() {
    let since = at("2026-02-28T00:00:00Z");
    let breakers: [Breaker; 8] = [
        |bytes| bytes[..bytes.len() / 2].to_vec(),
        |bytes| bytes[..bytes.len() - 1].to_vec(),
        |_| b"garbage bytes that are no columns at all".to_vec(),
        |bytes| [b"X".as_slice(), &bytes[1..]].concat(),
        |bytes| [&bytes[..4], &2u32.to_le_bytes(), &bytes[8..]].concat(),
        |_| Vec::new(),
        |bytes| [bytes, b"\0"].concat(),
        |bytes| vec![0; bytes.len()],
    ];
    for (n, breaker) in breakers.into_iter().enumerate() {
        let cache = tempfile::tempdir().unwrap();
        kept_all(cache.path(), &varied(at("2026-03-01T10:00:00Z"), 3));
        let day = cache.path().join(FOLDER).join("2026-03-01.jsonl");
        let cols = columns_of(&day);
        assert_eq!(same_calls_and_runs(cache.path(), since), 4);
        let good = std::fs::read(&cols).unwrap();
        std::fs::write(&cols, breaker(&good)).unwrap();
        assert_eq!(same_calls_and_runs(cache.path(), since), 4, "case {n}");
        let healed = std::fs::read(&cols).unwrap();
        assert_eq!(healed, good, "case {n}");
        assert!(columns::read(&healed, length_of(&day)).is_some());
    }
}

#[test]
fn columns_without_their_lines_give_no_calls() {
    let cache = tempfile::tempdir().unwrap();
    kept_all(cache.path(), &varied(at("2026-03-01T10:00:00Z"), 4));
    let since = at("2026-02-28T00:00:00Z");
    assert_eq!(read_calls(cache.path(), since).len(), 4);
    let day = cache.path().join(FOLDER).join("2026-03-01.jsonl");
    assert!(columns_of(&day).exists());
    std::fs::remove_file(&day).unwrap();
    assert!(read_calls(cache.path(), since).is_empty());
    assert!(read(cache.path(), since).is_empty());
}

#[test]
fn a_day_with_an_id_that_is_not_a_canonical_ulid_writes_no_columns_and_reads_right() {
    let since = at("2026-02-28T00:00:00Z");
    let lower = asked(at("2026-03-01T11:00:00Z"));
    let lowered = lower.id.to_lowercase();
    for bad in ["x-1".to_string(), lowered] {
        let cache = tempfile::tempdir().unwrap();
        let mut odd = asked(at("2026-03-01T10:00:00Z"));
        odd.id = bad;
        kept_all(cache.path(), &[odd, asked(at("2026-03-01T12:00:00Z"))]);
        assert_eq!(same_calls_and_runs(cache.path(), since), 2);
        assert_eq!(same_calls_and_runs(cache.path(), since), 2);
        assert!(columns_files(cache.path()).is_empty());
    }
}

#[test]
fn pruning_removes_old_columns_and_leftovers_and_keeps_recent_files_and_open_markers() {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join(FOLDER);
    let open = folder.join(OPEN);
    std::fs::create_dir_all(&open).unwrap();
    let old = [
        "2026-01-01.jsonl",
        "2026-01-01.cols",
        "2026-01-01.cols-123-0",
        "2026-01-02.cols-9-41",
    ];
    let recent = [
        "2026-02-10.jsonl",
        "2026-02-10.cols",
        "2026-02-10.cols-123-0",
        "2026-02-19.cols",
    ];
    for name in old.iter().chain(&recent) {
        std::fs::write(folder.join(name), b"x").unwrap();
    }
    std::fs::write(open.join("a.json"), b"{}").unwrap();
    pruned(&folder, at("2026-02-20T10:00:00Z"));
    for name in old {
        assert!(!folder.join(name).exists(), "{name}");
    }
    for name in recent {
        assert!(folder.join(name).exists(), "{name}");
    }
    assert!(open.join("a.json").exists());
}

#[test]
fn a_new_day_prunes_the_columns_of_the_days_it_drops() {
    let cache = tempfile::tempdir().unwrap();
    kept(cache.path(), &asked(at("2026-01-01T10:00:00Z")));
    assert_eq!(
        read_calls(cache.path(), at("2025-12-31T00:00:00Z")).len(),
        1
    );
    let folder = cache.path().join(FOLDER);
    assert!(folder.join("2026-01-01.cols").exists());
    kept(cache.path(), &asked(at("2026-03-01T10:00:00Z")));
    assert!(!folder.join("2026-01-01.cols").exists());
    assert!(!folder.join("2026-01-01.jsonl").exists());
}
