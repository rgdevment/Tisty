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
    let mut runs: Vec<Run> = (0..3).map(|_| ran(ago(0.0), 100)).collect();
    runs.push(ran(ago(28.0), 10_000));
    let meter = only(&runs);
    assert_eq!(meter.times.slow_ms, Some(100));
    let alone = only(&[ran(ago(28.0), 10_000)]);
    assert_eq!(alone.times.slow_ms, Some(10_000));
}

#[test]
fn a_recent_slow_run_still_shows() {
    let mut runs: Vec<Run> = (0..3).map(|_| ran(ago(0.0), 100)).collect();
    runs.push(ran(ago(0.0), 10_000));
    assert_eq!(only(&runs).times.slow_ms, Some(10_000));
}

#[test]
fn a_timed_out_call_is_a_sample_at_its_time_or_at_its_timeout() {
    let with = run("guard.sh", ago(0.0), Outcome::TimedOut, Some(7_000), 5);
    let without = run("guard.sh", ago(0.0), Outcome::TimedOut, None, 5);
    assert_eq!(only(&[with]).times.typical_ms, Some(7_000));
    let meter = only(&[without]);
    assert_eq!(meter.times.typical_ms, Some(5_000));
    assert_eq!(meter.times.timed, 1);
    assert_eq!(meter.counts.timed_out, 1);
}

#[test]
fn a_call_cut_by_the_agent_counts_but_gives_no_time() {
    let cut = run("guard.sh", ago(0.0), Outcome::CutByAgent, Some(9_000), 5);
    let meter = only(&[cut, ran(ago(0.0), 100)]);
    assert_eq!(meter.times.calls, 2);
    assert_eq!(meter.times.timed, 1);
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
    assert_eq!(names, vec![None, Some("Bash"), Some("Edit")]);
    let bash = &meter.tools[1];
    assert_eq!(bash.times.calls, 2);
    assert_eq!(bash.times.typical_ms, Some(100));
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
fn two_versions_give_two_parts_and_the_latest_run_names_the_version() {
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
        vec![(Some("aaaaaaaaaaaa"), 2), (Some("bbbbbbbbbbbb"), 1)]
    );
    assert_eq!(meter.version.as_deref(), Some("bbbbbbbbbbbb"));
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
    let meter = only(&[ran(ago(0.0), 100)]);
    let json = serde_json::to_value(&meter).unwrap();
    assert_eq!(json["typicalMs"], 100);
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
