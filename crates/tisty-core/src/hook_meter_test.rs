use super::*;

fn now() -> jiff::Timestamp {
    "2026-12-08T12:00:00Z".parse().unwrap()
}

fn ago(days: f64) -> jiff::Timestamp {
    now()
        .checked_sub(jiff::SignedDuration::from_secs_f64(days * 86_400.0))
        .unwrap()
}

fn run(hook: &str, at: jiff::Timestamp, outcome: Outcome, took: Option<u64>, timeout: u32) -> Run {
    let mut run = Run::asked(at, hook, "codex", "before-tool");
    run.outcome = outcome;
    run.took_ms = took;
    run.timeout_s = timeout;
    run
}

fn ran(at: jiff::Timestamp, took: u64) -> Run {
    run("guard.sh", at, Outcome::Ran, Some(took), 10)
}

fn only(runs: &[Run]) -> Meter {
    let mut all = measured(runs, now());
    assert_eq!(all.len(), 1);
    all.remove(0)
}

#[test]
fn typical_is_the_median_and_slow_the_ninetieth() {
    let runs: Vec<Run> = (1..=10).map(|n| ran(ago(0.0), n * 100)).collect();
    let meter = only(&runs);
    assert_eq!(meter.times.typical_ms, Some(500));
    assert_eq!(meter.times.slow_ms, Some(900));
    assert_eq!(meter.times.calls, 10);
    assert_eq!(meter.times.timed, 10);
}

#[test]
fn an_old_slow_run_weighs_less_than_recent_fast_ones() {
    let mut runs: Vec<Run> = (0..12).map(|_| ran(ago(0.0), 100)).collect();
    runs.push(ran(ago(28.0), 10_000));
    let meter = only(&runs);
    assert_eq!(meter.times.slow_ms, Some(100));
    let alone: Vec<Run> = (0..10).map(|_| ran(ago(28.0), 10_000)).collect();
    assert_eq!(only(&alone).times.slow_ms, Some(10_000));
}

#[test]
fn a_recent_slow_run_still_shows() {
    let mut runs: Vec<Run> = (0..8).map(|_| ran(ago(0.0), 100)).collect();
    runs.extend((0..3).map(|_| ran(ago(0.0), 10_000)));
    assert_eq!(only(&runs).times.slow_ms, Some(10_000));
}

#[test]
fn a_timed_out_call_is_a_sample_at_its_time_or_at_its_timeout() {
    let with: Vec<Run> = (0..5)
        .map(|_| run("guard.sh", ago(0.0), Outcome::TimedOut, Some(7_000), 5))
        .collect();
    let without: Vec<Run> = (0..5)
        .map(|_| run("guard.sh", ago(0.0), Outcome::TimedOut, None, 5))
        .collect();
    assert_eq!(only(&with).times.typical_ms, Some(7_000));
    let meter = only(&without);
    assert_eq!(meter.times.typical_ms, Some(5_000));
    assert_eq!(meter.times.timed, 5);
    assert_eq!(meter.counts.timed_out, 5);
}

#[test]
fn a_call_cut_by_the_agent_counts_but_gives_no_time() {
    let cut = run("guard.sh", ago(0.0), Outcome::CutByAgent, Some(9_000), 5);
    let mut runs: Vec<Run> = (0..5).map(|_| ran(ago(0.0), 100)).collect();
    runs.push(cut);
    let meter = only(&runs);
    assert_eq!(meter.times.calls, 6);
    assert_eq!(meter.times.timed, 5);
    assert_eq!(meter.times.typical_ms, Some(100));
    assert_eq!(meter.counts.cut_by_agent, 1);
}

#[test]
fn a_call_that_never_started_gives_no_time() {
    let meter = only(&[run("guard.sh", ago(0.0), Outcome::NoInterpreter, None, 5)]);
    assert_eq!(meter.times.timed, 0);
    assert_eq!(meter.times.typical_ms, None);
    assert_eq!(meter.times.slow_ms, None);
    assert_eq!(meter.times.slow_share, None);
}

#[test]
fn the_slow_share_uses_each_runs_own_deadline() {
    let mut runs: Vec<Run> = (0..3)
        .map(|n| {
            run(
                "guard.sh",
                ago(2.0 - f64::from(n) * 0.1),
                Outcome::Ran,
                Some(3_000),
                60,
            )
        })
        .collect();
    runs.extend((0..2).map(|_| run("guard.sh", ago(0.0), Outcome::Ran, Some(4_500), 5)));
    let share = only(&runs).times.slow_share.unwrap();
    assert!((share - 0.9).abs() < 1e-9, "{share}");
}

#[test]
fn the_reported_deadline_is_the_latest_one_that_is_not_zero() {
    let runs = vec![
        run("guard.sh", ago(0.1), Outcome::NoInterpreter, None, 0),
        run("guard.sh", ago(3.0), Outcome::Ran, Some(10), 5),
        run("guard.sh", ago(1.0), Outcome::Ran, Some(10), 20),
    ];
    assert_eq!(only(&runs).times.timeout_s, Some(20));
    let none = only(&[run("guard.sh", ago(0.0), Outcome::NoInterpreter, None, 0)]);
    assert_eq!(none.times.timeout_s, None);
}

#[test]
fn every_outcome_is_counted_and_published_follows() {
    let mut changed = run("guard.sh", ago(0.0), Outcome::Changed, Some(10), 5);
    changed.published = Some(true);
    let mut other = run("guard.sh", ago(0.0), Outcome::Changed, Some(10), 5);
    other.published = Some(false);
    let runs = vec![
        changed,
        other,
        ran(ago(0.0), 10),
        run("guard.sh", ago(0.0), Outcome::Failed, Some(10), 5),
        run("guard.sh", ago(0.0), Outcome::Unregistered, None, 5),
        run("guard.sh", ago(0.0), Outcome::NotStarted, None, 5),
        run("guard.sh", ago(0.0), Outcome::DistroUnread, None, 5),
        run("guard.sh", ago(0.0), Outcome::NoInterpreter, None, 5),
        run("guard.sh", ago(0.0), Outcome::NotAllowed, None, 5),
        run("guard.sh", ago(0.0), Outcome::TurnedOff, None, 5),
    ];
    let counts = only(&runs).counts;
    assert_eq!(counts.changed, 2);
    assert_eq!(counts.published, 1);
    assert_eq!(counts.failed, 1);
    assert_eq!(counts.unregistered, 1);
    assert_eq!(counts.not_started, 1);
    assert_eq!(counts.distro_unread, 1);
    assert_eq!(counts.no_interpreter, 1);
    assert_eq!(counts.not_allowed, 1);
    assert_eq!(counts.turned_off, 1);
    assert_eq!(counts.timed_out, 0);
}

#[test]
fn a_shut_door_or_a_missing_yes_is_neither_unchecked_nor_a_warning() {
    let runs = vec![
        run("guard.sh", ago(0.0), Outcome::NotAllowed, None, 5),
        run("guard.sh", ago(0.0), Outcome::TurnedOff, None, 5),
        ran(ago(0.0), 10),
    ];
    let meter = only(&runs);
    assert_eq!(meter.times.unchecked, 0);
    assert_eq!(meter.warning, None);
}

#[test]
fn unchecked_counts_what_is_amiss_over_the_whole_month() {
    let runs = vec![
        run("guard.sh", ago(20.0), Outcome::NoInterpreter, None, 5),
        run("guard.sh", ago(1.0), Outcome::Failed, Some(5), 5),
        run("guard.sh", ago(1.0), Outcome::NotAllowed, None, 5),
    ];
    assert_eq!(only(&runs).times.unchecked, 2);
}

#[test]
fn slow_warns_only_with_five_timed_runs_near_the_deadline() {
    let near = |n: usize| -> Vec<Run> {
        (0..n)
            .map(|_| run("guard.sh", ago(0.0), Outcome::Ran, Some(4_000), 5))
            .collect()
    };
    assert_eq!(only(&near(4)).warning, None);
    let warning = only(&near(5)).warning.unwrap();
    assert!(warning.slow);
    assert_eq!(warning.unchecked, 0);
    assert_eq!(warning.most, None);
    assert_eq!(warning.last, None);
}

#[test]
fn slow_does_not_warn_below_eighty_percent_of_the_deadline() {
    let runs: Vec<Run> = (0..8)
        .map(|_| run("guard.sh", ago(0.0), Outcome::Ran, Some(3_900), 5))
        .collect();
    assert_eq!(only(&runs).warning, None);
}

#[test]
fn only_the_last_week_of_unchecked_calls_warns() {
    let old = run("guard.sh", ago(8.0), Outcome::NoInterpreter, None, 5);
    assert_eq!(only(std::slice::from_ref(&old)).warning, None);
    let recent = run("guard.sh", ago(6.0), Outcome::NoInterpreter, None, 5);
    let warning = only(&[old, recent]).warning.unwrap();
    assert_eq!(warning.unchecked, 1);
    assert!(!warning.slow);
}

#[test]
fn the_warning_names_the_most_frequent_outcome_and_the_latest_call() {
    let runs = vec![
        run("guard.sh", ago(3.0), Outcome::NoInterpreter, None, 5),
        run("guard.sh", ago(2.0), Outcome::NoInterpreter, None, 5),
        run("guard.sh", ago(1.0), Outcome::Failed, Some(5), 5),
    ];
    let warning = only(&runs).warning.unwrap();
    assert_eq!(warning.unchecked, 3);
    assert_eq!(warning.most, Some("no-interpreter"));
    assert_eq!(warning.last, Some(ago(1.0)));
}

#[test]
fn a_tie_between_outcomes_settles_on_the_first_word_alphabetically() {
    let runs = vec![
        run("guard.sh", ago(2.0), Outcome::Failed, Some(5), 5),
        run("guard.sh", ago(1.0), Outcome::Changed, Some(5), 5),
    ];
    assert_eq!(only(&runs).warning.unwrap().most, Some("changed"));
}

#[test]
fn tools_and_seats_show_only_with_two_or_more_distinct_keys() {
    let mut one = ran(ago(0.0), 100);
    one.tool = Some("Bash".into());
    one.distro = Some("Ubuntu".into());
    let mut same = ran(ago(0.0), 300);
    same.tool = Some("Bash".into());
    same.distro = Some("Ubuntu".into());
    let meter = only(&[one.clone(), same.clone()]);
    assert!(meter.tools.is_empty());
    assert!(meter.seats.is_empty());

    let mut edit = ran(ago(0.0), 900);
    edit.tool = Some("Edit".into());
    let bare = ran(ago(0.0), 50);
    let meter = only(&[one, same, edit, bare]);
    let names: Vec<Option<&str>> = meter
        .tools
        .iter()
        .map(|part| part.name.as_deref())
        .collect();
    assert_eq!(names, vec![Some("Edit"), Some("Bash"), None]);
    assert_eq!(meter.tools_rest, None);
    let bash = &meter.tools[1];
    assert_eq!(bash.times.calls, 2);
    assert_eq!(bash.times.typical_ms, None);
    assert_eq!(bash.total_ms, 400);
    let seats: Vec<Option<&str>> = meter
        .seats
        .iter()
        .map(|part| part.name.as_deref())
        .collect();
    assert_eq!(seats, vec![None, Some("Ubuntu")]);
    assert_eq!(meter.seats[1].times.calls, 2);
}

fn versioned(at: jiff::Timestamp, version: Option<&str>) -> Run {
    let mut one = ran(at, 100);
    one.version = version.map(str::to_string);
    one
}

#[test]
fn two_versions_give_two_parts_latest_first_and_the_latest_run_names_the_version() {
    let meter = only(&[
        versioned(ago(3.0), Some("aaaaaaaaaaaa")),
        versioned(ago(2.0), Some("aaaaaaaaaaaa")),
        versioned(ago(1.0), Some("bbbbbbbbbbbb")),
    ]);
    let parts: Vec<(Option<&str>, u32)> = meter
        .versions
        .iter()
        .map(|part| (part.name.as_deref(), part.times.calls))
        .collect();
    assert_eq!(
        parts,
        vec![(Some("bbbbbbbbbbbb"), 1), (Some("aaaaaaaaaaaa"), 2)]
    );
    assert_eq!(meter.version.as_deref(), Some("bbbbbbbbbbbb"));
}

#[test]
fn a_version_that_comes_back_heads_the_list_again() {
    let meter = only(&[
        versioned(ago(3.0), Some("aaaaaaaaaaaa")),
        versioned(ago(2.0), Some("bbbbbbbbbbbb")),
        versioned(ago(1.0), Some("aaaaaaaaaaaa")),
    ]);
    let names: Vec<Option<&str>> = meter
        .versions
        .iter()
        .map(|part| part.name.as_deref())
        .collect();
    assert_eq!(names, vec![Some("aaaaaaaaaaaa"), Some("bbbbbbbbbbbb")]);
}

#[test]
fn old_lines_without_a_version_never_split_off_a_group_of_their_own() {
    let meter = only(&[
        versioned(ago(3.0), None),
        versioned(ago(2.0), None),
        versioned(ago(1.0), Some("bbbbbbbbbbbb")),
        versioned(ago(0.5), Some("bbbbbbbbbbbb")),
    ]);
    assert!(meter.versions.is_empty());
    assert_eq!(meter.version.as_deref(), Some("bbbbbbbbbbbb"));
    assert_eq!(meter.times.calls, 4);
}

#[test]
fn a_hook_whose_lines_all_lack_a_version_names_none() {
    let meter = only(&[versioned(ago(2.0), None), versioned(ago(1.0), None)]);
    assert!(meter.versions.is_empty());
    assert_eq!(meter.version, None);
}

#[test]
fn runs_are_grouped_by_hook_and_each_keeps_its_last_call() {
    let runs = vec![
        run("b.sh", ago(1.0), Outcome::Ran, Some(10), 5),
        run("a.sh", ago(5.0), Outcome::Ran, Some(10), 5),
        run("a.sh", ago(2.0), Outcome::Ran, Some(10), 5),
        run("b.sh", ago(4.0), Outcome::Ran, Some(10), 5),
    ];
    let meters = measured(&runs, now());
    let hooks: Vec<&str> = meters.iter().map(|meter| meter.hook.as_str()).collect();
    assert_eq!(hooks, vec!["a.sh", "b.sh"]);
    assert_eq!(meters[0].last, ago(2.0));
    assert_eq!(meters[1].last, ago(1.0));
    assert_eq!(meters[0].times.calls, 2);
}

#[test]
fn no_runs_make_no_meters() {
    assert!(measured(&[], now()).is_empty());
}

#[test]
fn a_meter_serializes_in_camel_case_with_its_times_flattened() {
    let runs: Vec<Run> = (0..5).map(|_| ran(ago(0.0), 100)).collect();
    let json = serde_json::to_value(only(&runs)).unwrap();
    assert_eq!(json["typicalMs"], 100);
    assert!(json["slowMs"].is_null());
    assert_eq!(json["counts"]["timedOut"], 0);
    assert!(json["warning"].is_null());
}

#[test]
fn read_measures_the_kept_runs_of_the_last_thirty_days() {
    let cache = tempfile::tempdir().unwrap();
    for (days, took) in [(1.0, 100), (2.0, 300), (45.0, 9_000)] {
        crate::hook_runs::kept(cache.path(), &ran(ago(days), took));
    }
    let meters = read(cache.path(), now());
    assert_eq!(meters.len(), 1);
    assert_eq!(meters[0].times.calls, 2);
    assert_eq!(meters[0].last, ago(1.0));
}

#[test]
fn read_over_an_empty_cache_is_empty() {
    let cache = tempfile::tempdir().unwrap();
    assert!(read(cache.path(), now()).is_empty());
}

fn shaped(mut one: Run, event: &str, tool: Option<&str>, code: Option<i32>) -> Run {
    one.event = event.into();
    one.tool = tool.map(str::to_string);
    one.code = code;
    one
}

fn timed_runs(n: usize) -> Vec<Run> {
    (0..n).map(|_| ran(ago(0.0), 100)).collect()
}

#[test]
fn percentiles_stay_empty_below_their_minimum_and_show_at_it() {
    let table = [
        (4, false, false),
        (5, true, false),
        (9, true, false),
        (10, true, true),
    ];
    for (n, typical, slow) in table {
        let meter = only(&timed_runs(n));
        assert_eq!(meter.times.typical_ms.is_some(), typical, "{n} timed");
        assert_eq!(meter.times.slow_ms.is_some(), slow, "{n} timed");
        assert_eq!(meter.times.timed, u32::try_from(n).unwrap());
    }
}

#[test]
fn only_ran_failed_and_timed_out_calls_count_as_ran_while_calls_counts_all() {
    let outcomes = [
        Outcome::Ran,
        Outcome::Failed,
        Outcome::TimedOut,
        Outcome::NotAllowed,
        Outcome::TurnedOff,
        Outcome::Unregistered,
        Outcome::CutByAgent,
        Outcome::Changed,
        Outcome::NoInterpreter,
        Outcome::NotStarted,
        Outcome::DistroUnread,
    ];
    let runs: Vec<Run> = outcomes
        .iter()
        .map(|outcome| run("guard.sh", ago(0.0), *outcome, Some(10), 5))
        .collect();
    let meter = only(&runs);
    assert_eq!(meter.ran, 3);
    assert_eq!(meter.times.calls, 11);
}

#[test]
fn the_total_time_sums_every_call_that_has_one() {
    let runs = vec![
        ran(ago(0.0), 100),
        run("guard.sh", ago(0.0), Outcome::Failed, Some(200), 5),
        run("guard.sh", ago(0.0), Outcome::TimedOut, None, 5),
        run("guard.sh", ago(0.0), Outcome::CutByAgent, Some(9_000), 5),
        run("guard.sh", ago(0.0), Outcome::NoInterpreter, None, 5),
    ];
    assert_eq!(only(&runs).total_ms, 5_300);
}

#[test]
fn acted_counts_a_ran_two_only_for_before_tool_and_stop() {
    let two = Some(2);
    let runs = vec![
        shaped(ran(ago(0.0), 10), "before-tool", None, two),
        shaped(ran(ago(0.0), 10), "stop", None, two),
        shaped(ran(ago(0.0), 10), "after-tool", None, two),
        shaped(ran(ago(0.0), 10), "before-tool", None, Some(0)),
        shaped(ran(ago(0.0), 10), "before-tool", None, None),
        shaped(
            run("guard.sh", ago(0.0), Outcome::Failed, Some(10), 5),
            "before-tool",
            None,
            two,
        ),
    ];
    assert_eq!(only(&runs).acted, 2);
}

#[test]
fn first_and_last_are_the_earliest_and_latest_calls_whatever_the_order() {
    let meter = only(&[ran(ago(2.0), 10), ran(ago(9.0), 10), ran(ago(0.5), 10)]);
    assert_eq!(meter.first, ago(9.0));
    assert_eq!(meter.last, ago(0.5));
}

#[test]
fn days_group_by_the_local_day_with_calls_unchecked_and_acted() {
    let at = |text: &str| -> jiff::Timestamp { text.parse().unwrap() };
    let late = run(
        "guard.sh",
        at("2026-12-08T01:00:00Z"),
        Outcome::NoInterpreter,
        None,
        5,
    );
    let acted = shaped(
        ran(at("2026-12-08T04:00:00Z"), 10),
        "before-tool",
        None,
        Some(2),
    );
    let plain = ran(at("2026-12-08T05:00:00Z"), 10);
    let runs = vec![late, acted, plain];
    let zone = jiff::tz::TimeZone::fixed(jiff::tz::offset(-3));
    let meters = measured_with(&Calls::of(&runs), now(), &zone, &|_| None);
    let days: Vec<(&str, u32, u32, u32)> = meters[0]
        .days
        .iter()
        .map(|day| (day.day.as_str(), day.calls, day.unchecked, day.acted))
        .collect();
    assert_eq!(days, vec![("2026-12-07", 1, 1, 0), ("2026-12-08", 2, 0, 1)]);
    let utc = only(&runs);
    assert_eq!(utc.days.len(), 1);
    assert_eq!(utc.days[0].day, "2026-12-08");
    assert_eq!(utc.days[0].calls, 3);
}

#[test]
fn the_slowest_are_three_of_the_current_version_with_whether_they_acted() {
    let mut runs = vec![versioned(ago(3.0), Some("aaaaaaaaaaaa"))];
    runs[0].took_ms = Some(50_000);
    for (days, took) in [(2.0, 100), (1.9, 200), (1.8, 300), (1.7, 400), (1.6, 500)] {
        let mut one = versioned(ago(days), Some("bbbbbbbbbbbb"));
        one.took_ms = Some(took);
        runs.push(one);
    }
    runs[5] = shaped(runs[5].clone(), "before-tool", Some("Bash"), Some(2));
    let slowest = only(&runs).slowest;
    let seen: Vec<(u64, bool)> = slowest.iter().map(|one| (one.took_ms, one.acted)).collect();
    assert_eq!(seen, vec![(500, true), (400, false), (300, false)]);
    assert_eq!(slowest[0].tool.as_deref(), Some("Bash"));
    assert_eq!(slowest[0].at, ago(1.6));
}

#[test]
fn the_slowest_of_equal_times_puts_the_latest_first() {
    let runs: Vec<Run> = (0..4).map(|n| ran(ago(4.0 - f64::from(n)), 100)).collect();
    let slowest = only(&runs).slowest;
    let ats: Vec<jiff::Timestamp> = slowest.iter().map(|one| one.at).collect();
    assert_eq!(ats, vec![ago(1.0), ago(2.0), ago(3.0)]);
}

fn five_tools() -> Vec<Run> {
    let mut runs = Vec::new();
    for (name, took) in [
        ("Bash", 1_000),
        ("Edit", 800),
        ("Read", 600),
        ("Grep", 400),
        ("Glob", 200),
        ("Glob", 100),
    ] {
        let mut one = ran(ago(0.0), took);
        one.tool = Some(name.into());
        runs.push(one);
    }
    runs.push(run("guard.sh", ago(0.0), Outcome::NotAllowed, None, 5).with_tool(Some("Glob")));
    runs
}

#[test]
fn the_top_three_tools_by_total_time_show_and_the_rest_fold() {
    let meter = only(&five_tools());
    let tools: Vec<(Option<&str>, u32, u64)> = meter
        .tools
        .iter()
        .map(|tool| (tool.name.as_deref(), tool.ran, tool.total_ms))
        .collect();
    assert_eq!(
        tools,
        vec![
            (Some("Bash"), 1, 1_000),
            (Some("Edit"), 1, 800),
            (Some("Read"), 1, 600)
        ]
    );
    assert_eq!(
        meter.tools_rest,
        Some(Rest {
            tools: 2,
            calls: 3,
            total_ms: 700
        })
    );
}

#[test]
fn tools_with_equal_time_order_by_ran_calls_then_name() {
    let mut runs = Vec::new();
    for (name, took) in [("Z", 100), ("Y", 100), ("X", 50), ("X", 50)] {
        let mut one = ran(ago(0.0), took);
        one.tool = Some(name.into());
        runs.push(one);
    }
    let meter = only(&runs);
    let names: Vec<Option<&str>> = meter
        .tools
        .iter()
        .map(|tool| tool.name.as_deref())
        .collect();
    assert_eq!(names, vec![Some("X"), Some("Y"), Some("Z")]);
    assert_eq!(meter.tools_rest, None);
}

#[test]
fn a_tool_counts_its_acts() {
    let mut runs = vec![
        shaped(ran(ago(0.0), 10), "before-tool", Some("Bash"), Some(2)),
        shaped(ran(ago(0.0), 10), "before-tool", Some("Bash"), Some(0)),
        shaped(ran(ago(0.0), 10), "before-tool", Some("Edit"), Some(0)),
    ];
    runs[2].took_ms = Some(900);
    let meter = only(&runs);
    let acts: Vec<(Option<&str>, u32)> = meter
        .tools
        .iter()
        .map(|tool| (tool.name.as_deref(), tool.acted))
        .collect();
    assert_eq!(acts, vec![(Some("Edit"), 0), (Some("Bash"), 1)]);
}

#[test]
fn timing_comes_from_the_current_version_while_the_calls_cover_both() {
    let mut runs: Vec<Run> = (0..10)
        .map(|n| {
            let mut one = run(
                "guard.sh",
                ago(4.0 - f64::from(n) * 0.01),
                Outcome::Ran,
                Some(5_000),
                10,
            );
            one.version = Some("aaaaaaaaaaaa".into());
            one
        })
        .collect();
    runs.push(run("guard.sh", ago(3.5), Outcome::NoInterpreter, None, 10));
    runs.extend((0..10).map(|n| {
        let mut one = run(
            "guard.sh",
            ago(1.0 - f64::from(n) * 0.01),
            Outcome::Ran,
            Some(100),
            20,
        );
        one.version = Some("bbbbbbbbbbbb".into());
        one
    }));
    let meter = only(&runs);
    assert_eq!(meter.times.calls, 21);
    assert_eq!(meter.times.timed, 10);
    assert_eq!(meter.times.typical_ms, Some(100));
    assert_eq!(meter.times.slow_ms, Some(100));
    assert_eq!(meter.times.timeout_s, Some(20));
    assert_eq!(meter.times.unchecked, 1);
    let share = meter.times.slow_share.unwrap();
    assert!((share - 0.005).abs() < 1e-9, "{share}");
    assert_eq!(meter.versions.len(), 2);
    assert_eq!(meter.versions[0].times.slow_ms, Some(100));
    assert_eq!(meter.versions[1].times.slow_ms, Some(5_000));
}

#[test]
fn calls_without_a_version_join_the_current_one_only_from_its_first_call_on() {
    let mut runs: Vec<Run> = (0..3)
        .map(|n| {
            run(
                "guard.sh",
                ago(5.0 - f64::from(n) * 0.1),
                Outcome::Ran,
                Some(9_000),
                5,
            )
        })
        .collect();
    runs.extend((0..5).map(|n| {
        let mut one = ran(ago(3.0 - f64::from(n) * 0.1), 100);
        one.version = Some("bbbbbbbbbbbb".into());
        one
    }));
    runs.extend((0..2).map(|n| {
        run(
            "guard.sh",
            ago(1.0 - f64::from(n) * 0.1),
            Outcome::Ran,
            Some(300),
            5,
        )
    }));
    let meter = only(&runs);
    assert_eq!(meter.times.calls, 10);
    assert_eq!(meter.times.timed, 7);
    let took: Vec<u64> = meter.slowest.iter().map(|one| one.took_ms).collect();
    assert_eq!(took, vec![300, 300, 100]);
}

#[test]
fn a_plain_measure_carries_no_score() {
    assert_eq!(only(&timed_runs(3)).score, None);
}

#[test]
fn the_meter_serializes_its_new_fields_in_camel_case() {
    let json = serde_json::to_value(only(&five_tools())).unwrap();
    assert_eq!(json["totalMs"], 3_100);
    assert_eq!(json["toolsRest"]["tools"], 2);
    assert_eq!(json["toolsRest"]["calls"], 3);
    assert_eq!(json["toolsRest"]["totalMs"], 700);
    assert_eq!(json["tools"][0]["totalMs"], 1_000);
    assert_eq!(json["slowest"][0]["tookMs"], 1_000);
    assert!(json["slowest"][0]["acted"].is_boolean());
    assert!(json["score"].is_null());

    let json = serde_json::to_value(only(&timed_runs(2))).unwrap();
    assert!(json["toolsRest"].is_null());
    assert_eq!(json["slowest"].as_array().unwrap().len(), 2);
}

fn told(code: Option<i32>, acted: Option<bool>, spoke: Option<bool>) -> Run {
    let mut one = shaped(ran(ago(0.0), 10), "before-tool", None, code);
    one.acted = acted;
    one.spoke = spoke;
    one
}

#[test]
fn a_run_that_says_it_acted_counts_as_acted_whatever_its_code() {
    let runs = vec![
        told(Some(0), Some(true), None),
        told(None, Some(true), None),
    ];
    assert_eq!(only(&runs).acted, 2);
}

#[test]
fn a_run_that_says_it_did_not_act_does_not_count_even_with_a_two() {
    let runs = vec![
        told(Some(2), Some(false), None),
        told(Some(2), Some(false), None),
    ];
    assert_eq!(only(&runs).acted, 0);
}

#[test]
fn an_old_line_without_acted_still_counts_a_two_on_before_tool_as_acting() {
    let mut old = told(Some(2), None, None);
    old.event = "before-tool".into();
    let mut after = told(Some(2), None, None);
    after.event = "after-tool".into();
    assert_eq!(only(&[old, after]).acted, 1);
}

#[test]
fn spoke_is_what_the_run_kept() {
    let calls = Calls::of(&[
        told(Some(2), Some(true), Some(false)),
        told(Some(2), Some(true), Some(true)),
        told(Some(2), Some(true), None),
    ]);
    assert_eq!(spoke(calls.call(0)), Some(false));
    assert_eq!(spoke(calls.call(1)), Some(true));
    assert_eq!(spoke(calls.call(2)), None);
}

#[test]
fn acts_that_gave_no_reason_reach_the_mute_cost_of_the_score() {
    let runs: Vec<Run> = (0..120)
        .map(|n| {
            let at = ago(8.0 - f64::from(n) * 0.05);
            let mut one = shaped(ran(at, 10), "before-tool", None, Some(0));
            one.acted = Some(n < 10);
            one.spoke = (n < 10).then_some(false);
            one
        })
        .collect();
    let declared = Declared {
        event: "before-tool".into(),
        tools: "Bash".into(),
        ..Declared::default()
    };
    let meters = measured_with(&Calls::of(&runs), now(), &jiff::tz::TimeZone::UTC, &|_| {
        Some(declared.clone())
    });
    let score = meters[0].score.as_ref().unwrap();
    let fits = score
        .parts
        .iter()
        .find(|part| part.kind == score::Kind::Fits)
        .unwrap();
    assert_eq!(fits.why, score::Why::Mute);
    assert_eq!(fits.count, Some(10));
}
