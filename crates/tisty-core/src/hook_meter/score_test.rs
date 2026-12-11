use super::*;
use crate::hook_runs::{Calls, Run};

const DAY: i64 = 86_400;

fn now() -> jiff::Timestamp {
    "2026-12-08T12:00:00Z".parse().unwrap()
}

fn back(secs: i64) -> jiff::Timestamp {
    now()
        .checked_sub(jiff::SignedDuration::from_secs(secs))
        .unwrap()
}

fn call(at: jiff::Timestamp, event: &str, version: Option<&str>) -> Run {
    let mut one = Run::asked(at, "guard.sh", "codex", event);
    one.outcome = Outcome::Ran;
    one.took_ms = Some(50);
    one.timeout_s = 0;
    one.version = version.map(str::to_string);
    one
}

fn over(n: usize, days: i64, event: &str, version: Option<&str>) -> Vec<Run> {
    let span = days * DAY;
    let step = span / i64::try_from(n).unwrap();
    (0..n)
        .map(|i| {
            let at = back(span - i64::try_from(i).unwrap() * step);
            call(at, event, version)
        })
        .collect()
}

fn within(n: usize, hours: usize, event: &str) -> Vec<Run> {
    (0..n)
        .map(|i| {
            let secs = 60 + i64::try_from(i % hours).unwrap() * 3_600;
            call(back(secs), event, None)
        })
        .collect()
}

fn asking(event: &str) -> Declared {
    Declared {
        event: event.into(),
        tools: "Bash".into(),
        ..Declared::default()
    }
}

fn judged(mut runs: Vec<Run>, declared: &Declared) -> Score {
    runs.sort_by_key(|one| one.at);
    let calls = Calls::of(&runs);
    let all: Vec<Call> = calls.iter().collect();
    scored(&all, declared, now())
}

fn part_of(score: &Score, kind: Kind) -> Part {
    score
        .parts
        .iter()
        .find(|one| one.kind == kind)
        .unwrap()
        .clone()
}

fn with_unchecked(total: usize, bad: usize, outcome: Outcome) -> Vec<Run> {
    let mut runs = over(total, 8, "after-tool", None);
    for one in runs.iter_mut().take(bad) {
        one.outcome = outcome;
        one.took_ms = None;
    }
    runs
}

fn reliable_of(runs: Vec<Run>) -> Part {
    part_of(&judged(runs, &asking("after-tool")), Kind::Reliable)
}

fn split_tools(n: usize, bash: usize) -> Vec<Run> {
    let mut runs = over(n, 8, "before-tool", None);
    for (i, one) in runs.iter_mut().enumerate() {
        let name = if i < bash { "Bash" } else { "Read" };
        one.tool = Some(name.into());
    }
    runs[0].code = Some(2);
    runs
}

fn effect_of(runs: Vec<Run>, declared: &Declared) -> Part {
    part_of(&judged(runs, declared), Kind::Effect)
}

fn paced(event: &str, took: u64, timeout: u32, n: usize) -> Part {
    let mut runs = over(n, 8, event, None);
    for one in &mut runs {
        one.took_ms = Some(took);
        one.timeout_s = timeout;
    }
    part_of(&judged(runs, &asking(event)), Kind::Fast)
}

fn fitted(runs: Vec<Run>, declared: &Declared) -> Part {
    part_of(&judged(runs, declared), Kind::Fits)
}

fn quiet() -> Vec<Run> {
    over(100, 8, "before-tool", None)
}

fn after_tool_with(took: u64, unchecked: usize) -> Vec<Run> {
    let mut runs = over(100 + unchecked, 8, "after-tool", None);
    for (i, one) in runs.iter_mut().enumerate() {
        if i < unchecked {
            one.outcome = Outcome::NoInterpreter;
            one.took_ms = None;
        } else {
            one.took_ms = Some(took);
        }
    }
    runs
}

#[test]
fn below_eight_hours_there_is_no_grade_and_the_wait_says_how_far_it_is() {
    let score = judged(within(100, 7, "after-tool"), &asking("after-tool"));
    assert_eq!(score.grade, None);
    assert_eq!(
        score.wait,
        Some(Wait {
            hours: 7,
            of_hours: 8,
            calls: 100,
            of_calls: 100
        })
    );
}

#[test]
fn below_a_hundred_ran_calls_there_is_no_grade_on_tool_events() {
    let score = judged(over(99, 8, "before-tool", None), &asking("before-tool"));
    assert_eq!(score.grade, None);
    let wait = score.wait.unwrap();
    assert_eq!((wait.calls, wait.of_calls), (99, 100));
}

#[test]
fn exactly_at_the_minimum_on_a_tool_event_it_is_graded() {
    for event in ["before-tool", "after-tool"] {
        let score = judged(over(100, 8, event, None), &asking(event));
        assert_eq!(score.wait, None, "{event}");
        assert_eq!(score.grade, Some(5), "{event}");
    }
    let score = judged(within(100, 8, "after-tool"), &asking("after-tool"));
    assert_eq!(score.wait, None);
    assert_eq!(score.grade, Some(5));
}

#[test]
fn off_tool_events_need_only_twenty_ran_calls() {
    for event in ["start", "prompt", "stop"] {
        let short = judged(over(19, 8, event, None), &asking(event));
        assert_eq!(short.grade, None, "{event}");
        let wait = short.wait.unwrap();
        assert_eq!((wait.calls, wait.of_calls), (19, 20), "{event}");
        let enough = judged(over(20, 8, event, None), &asking(event));
        assert_eq!(enough.wait, None, "{event}");
        assert_eq!(enough.grade, Some(5), "{event}");
    }
}

#[test]
fn calls_that_did_not_run_do_not_count_toward_the_minimum() {
    let mut runs = over(100, 8, "after-tool", None);
    runs[0].outcome = Outcome::NoInterpreter;
    let score = judged(runs, &asking("after-tool"));
    assert_eq!(score.grade, None);
    assert_eq!(score.wait.unwrap().calls, 99);
}

#[test]
fn a_version_with_no_calls_yet_has_no_grade_and_keeps_the_one_before() {
    let mut runs = over(103, 8, "before-tool", Some("aaa"));
    for one in runs.iter_mut().take(3) {
        one.outcome = Outcome::NoInterpreter;
        one.took_ms = None;
    }
    let mut declared = asking("before-tool");
    declared.version = Some("bbb".into());
    let score = judged(runs, &declared);
    assert_eq!(score.grade, None);
    assert_eq!(
        score.wait,
        Some(Wait {
            hours: 0,
            of_hours: 8,
            calls: 0,
            of_calls: 100
        })
    );
    assert_eq!(score.since, None);
    assert_eq!(score.before, Some(3));
}

#[test]
fn the_new_version_starts_its_own_count_from_its_first_call() {
    let mut runs = over(100, 8, "before-tool", Some("aaa"));
    runs.extend([5_400, 3_600, 0].map(|secs| call(back(secs), "before-tool", Some("bbb"))));
    let mut declared = asking("before-tool");
    declared.version = Some("bbb".into());
    let score = judged(runs, &declared);
    assert_eq!(score.grade, None);
    assert_eq!(score.since, Some(back(5_400)));
    let wait = score.wait.unwrap();
    assert_eq!((wait.calls, wait.hours), (3, 3));
    assert_eq!(score.before, Some(5));
}

#[test]
fn without_an_older_version_there_is_nothing_before() {
    let mut declared = asking("after-tool");
    declared.version = Some("aaa".into());
    let score = judged(over(100, 8, "after-tool", Some("aaa")), &declared);
    assert_eq!(score.before, None);
    assert_eq!(score.grade, Some(5));
}

fn grades(score: &Score) -> Vec<(&str, Option<u8>)> {
    score
        .versions
        .iter()
        .map(|one| (one.version.as_str(), one.grade))
        .collect()
}

fn running(event: &str, version: &str) -> Declared {
    let mut declared = asking(event);
    declared.version = Some(version.into());
    declared
}

// `n` calls of one version, evenly from `from` days ago to `to` days ago, each taking `ms`.
fn spread(n: i64, from: i64, to: i64, version: &str, ms: u64) -> Vec<Run> {
    let step = (from - to) * DAY / n;
    (0..n)
        .map(|i| {
            let mut one = call(back(from * DAY - i * step), "after-tool", Some(version));
            one.took_ms = Some(ms);
            one
        })
        .collect()
}

#[test]
fn each_version_has_its_grade_latest_first_and_agrees_with_the_header() {
    let mut runs = spread(100, 28, 20, "aaa", 12_000);
    runs.extend(spread(100, 18, 10, "bbb", 3_000));
    runs.extend(spread(100, 8, 0, "ccc", 50));
    let score = judged(runs, &running("after-tool", "ccc"));
    assert_eq!(
        grades(&score),
        vec![("ccc", Some(5)), ("bbb", Some(3)), ("aaa", Some(2))]
    );
    assert_eq!(score.grade, Some(5));
    assert_eq!(score.before, Some(3));
}

#[test]
fn a_version_that_comes_back_is_graded_as_the_running_one() {
    let mut runs = spread(100, 20, 10, "aaa", 3_000);
    runs.extend(spread(2, 6, 5, "bbb", 50));
    runs.extend(spread(100, 4, 0, "aaa", 3_000));
    let score = judged(runs, &running("after-tool", "aaa"));
    assert_eq!(grades(&score), vec![("aaa", Some(3)), ("bbb", None)]);
    assert_eq!(score.grade, Some(3));
    assert_eq!(score.before, None);
}

#[test]
fn a_running_version_with_no_calls_heads_no_row() {
    let mut runs = over(100, 20, "after-tool", Some("aaa"));
    runs.extend(over(100, 8, "after-tool", Some("bbb")));
    let score = judged(runs, &running("after-tool", "ccc"));
    let listed: Vec<&str> = grades(&score).into_iter().map(|(one, _)| one).collect();
    assert_eq!(listed, vec!["bbb", "aaa"]);
    assert_eq!(score.grade, None);
    assert_eq!(score.before, score.versions[0].grade);
}

#[test]
fn calls_without_a_version_are_graded_with_the_running_one_only() {
    let mut runs = over(100, 20, "after-tool", None);
    runs.extend(over(100, 8, "after-tool", Some("bbb")));
    let score = judged(runs, &running("after-tool", "bbb"));
    assert!(score.versions.is_empty());
}

#[test]
fn one_version_lists_none() {
    let score = judged(
        over(100, 8, "after-tool", Some("aaa")),
        &running("after-tool", "aaa"),
    );
    assert!(score.versions.is_empty());
    assert_eq!(score.grade, Some(5));
}

#[test]
fn the_reliable_grade_falls_at_each_cut_and_just_past_it() {
    let table = [
        (0, 5),
        (1, 4),
        (5, 4),
        (6, 3),
        (20, 3),
        (21, 2),
        (100, 2),
        (101, 1),
        (500, 1),
    ];
    for (bad, want) in table {
        let part = reliable_of(with_unchecked(1_000, bad, Outcome::NoInterpreter));
        assert_eq!(part.grade, Some(want), "{bad} unchecked of 1000");
    }
}

#[test]
fn a_failed_run_is_unchecked_like_any_other_that_went_amiss() {
    let part = reliable_of(with_unchecked(1_000, 6, Outcome::Failed));
    assert_eq!(part.grade, Some(3));
    assert_eq!(part.why, Why::Some);
    assert_eq!(part.count, Some(6));
    assert_eq!(part.of, Some(1_000));
}

#[test]
fn no_unchecked_call_means_five_with_nothing_to_count() {
    let part = reliable_of(with_unchecked(1_000, 0, Outcome::NoInterpreter));
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);
    assert_eq!((part.count, part.of, part.advice), (None, None, None));
}

#[test]
fn a_shut_door_or_a_turned_off_hook_leaves_the_denominator_and_is_never_unchecked() {
    let mut runs = over(200, 8, "after-tool", None);
    for (i, one) in runs.iter_mut().enumerate() {
        if i < 100 {
            one.outcome = if i < 50 {
                Outcome::NotAllowed
            } else {
                Outcome::TurnedOff
            };
            one.took_ms = None;
        }
    }
    let part = reliable_of(runs);
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);

    let mut runs = over(200, 8, "after-tool", None);
    for (i, one) in runs.iter_mut().enumerate() {
        if i < 101 {
            one.outcome = if i == 100 {
                Outcome::NoInterpreter
            } else {
                Outcome::NotAllowed
            };
            one.took_ms = None;
        }
    }
    let part = reliable_of(runs);
    assert_eq!(part.grade, Some(3));
    assert_eq!(part.count, Some(1));
    assert_eq!(part.of, Some(100));
}

#[test]
fn a_hook_with_only_shut_doors_has_nothing_to_grade_for_reliability() {
    let mut runs = over(10, 8, "after-tool", None);
    for one in &mut runs {
        one.outcome = Outcome::NotAllowed;
    }
    let part = reliable_of(runs);
    assert_eq!(part.grade, None);
    assert_eq!(part.why, Why::Few);
}

#[test]
fn an_unchecked_call_that_was_published_caps_reliability_at_two() {
    let mut runs = with_unchecked(1_000, 1, Outcome::NoInterpreter);
    runs[0].published = Some(true);
    let part = reliable_of(runs);
    assert_eq!(part.grade, Some(2));
    assert_eq!(part.why, Why::Published);
    assert_eq!(part.count, Some(1));
    assert_eq!(part.of, Some(1_000));
    assert_eq!(part.advice, Some(Advice::Verify));

    let mut runs = with_unchecked(1_000, 1, Outcome::NoInterpreter);
    runs[0].published = Some(false);
    let part = reliable_of(runs);
    assert_eq!(part.grade, Some(4));
    assert_eq!(part.why, Why::Some);
}

#[test]
fn a_published_flag_on_a_shut_door_does_not_cap_reliability() {
    let mut runs = over(1_000, 8, "after-tool", None);
    runs[0].outcome = Outcome::NotAllowed;
    runs[0].published = Some(true);
    let part = reliable_of(runs);
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);
}

#[test]
fn reliability_advises_verifying_only_at_three_or_below() {
    let table = [(0, None), (1, None), (5, None), (6, Some(Advice::Verify))];
    for (bad, want) in table {
        let part = reliable_of(with_unchecked(1_000, bad, Outcome::NoInterpreter));
        assert_eq!(part.advice, want, "{bad} unchecked");
    }
}

#[test]
fn effect_is_not_seen_on_hooks_that_do_not_stop_anything() {
    for event in ["after-tool", "prompt", "start"] {
        let part = effect_of(over(100, 8, event, None), &asking(event));
        assert_eq!(part.grade, None, "{event}");
        assert_eq!(part.why, Why::Unseen, "{event}");
    }
}

#[test]
fn the_effect_grade_follows_the_share_of_calls_on_the_tools_where_it_acted() {
    let table = [
        (100, 5),
        (90, 5),
        (89, 4),
        (70, 4),
        (69, 3),
        (40, 3),
        (39, 2),
        (1, 2),
    ];
    for (bash, want) in table {
        let part = effect_of(split_tools(100, bash), &asking("before-tool"));
        assert_eq!(part.grade, Some(want), "{bash} of 100");
    }
}

#[test]
fn acting_on_one_tool_names_it_and_counts_the_acts() {
    let part = effect_of(split_tools(100, 80), &asking("before-tool"));
    assert_eq!(part.why, Why::On);
    assert_eq!(part.name.as_deref(), Some("Bash"));
    assert_eq!(part.count, Some(1));
    assert!((part.share.unwrap() - 0.2).abs() < 1e-9);
}

#[test]
fn acting_on_several_tools_is_spread_and_names_none() {
    let mut runs = split_tools(100, 50);
    runs[99].tool = Some("Edit".into());
    runs[99].code = Some(2);
    let part = effect_of(runs, &asking("before-tool"));
    assert_eq!(part.why, Why::Spread);
    assert_eq!(part.name, None);
    assert_eq!(part.count, Some(2));
    assert_eq!(part.grade, Some(3));
}

#[test]
fn a_guard_that_never_acted_waits_for_five_hundred_calls_and_seven_days() {
    let table = [(499, 8), (500, 6), (100, 30)];
    for (n, days) in table {
        let part = effect_of(over(n, days, "before-tool", None), &asking("before-tool"));
        assert_eq!(part.grade, None, "{n} calls over {days} days");
        assert_eq!(part.why, Why::Early, "{n} calls over {days} days");
    }
}

#[test]
fn a_guard_that_never_acted_in_five_hundred_calls_over_seven_days_gets_two() {
    for days in [7, 8] {
        let part = effect_of(over(500, days, "before-tool", None), &asking("before-tool"));
        assert_eq!(part.grade, Some(2), "{days} days");
        assert_eq!(part.why, Why::Never);
        assert_eq!(part.count, Some(500));
        assert_eq!(part.advice, Some(Advice::Leave));
    }
}

#[test]
fn a_stop_hook_that_acted_even_once_gets_five() {
    let mut runs = over(30, 8, "stop", None);
    runs[3].code = Some(2);
    let part = effect_of(runs, &asking("stop"));
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::On);
    assert_eq!(part.count, Some(1));
    assert_eq!(part.advice, None);
}

#[test]
fn a_stop_hook_that_never_acted_waits_for_a_hundred_turns_and_seven_days() {
    for (n, days) in [(99, 8), (100, 6)] {
        let part = effect_of(over(n, days, "stop", None), &asking("stop"));
        assert_eq!(part.grade, None, "{n} turns over {days} days");
        assert_eq!(part.why, Why::Early);
    }
    let part = effect_of(over(100, 7, "stop", None), &asking("stop"));
    assert_eq!(part.grade, Some(2));
    assert_eq!(part.why, Why::Never);
    assert_eq!(part.advice, Some(Advice::Leave));
}

#[test]
fn a_hook_for_any_tool_that_only_acts_on_the_shell_is_told_to_narrow() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    let part = effect_of(split_tools(100, 50), &declared);
    assert_eq!(part.grade, Some(3));
    assert_eq!(part.advice, Some(Advice::Narrow));
    assert_eq!(part.to, Some("shell"));
}

#[test]
fn narrowing_is_advised_only_at_three_or_below_and_only_for_any() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    let part = effect_of(split_tools(100, 80), &declared);
    assert_eq!(part.grade, Some(4));
    assert_eq!((part.advice, part.to), (None, None));

    let part = effect_of(split_tools(100, 50), &asking("before-tool"));
    assert_eq!(part.grade, Some(3));
    assert_eq!((part.advice, part.to), (None, None));
}

#[test]
fn acts_in_two_families_are_not_narrowed_to_one() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    let mut runs = split_tools(100, 50);
    runs[99].tool = Some("Edit".into());
    runs[99].code = Some(2);
    let part = effect_of(runs, &declared);
    assert_eq!((part.advice, part.to), (None, None));
}

#[test]
fn a_guardian_that_never_stops_anything_pulls_an_otherwise_perfect_hook_to_three() {
    let score = judged(over(500, 8, "before-tool", None), &asking("before-tool"));
    assert_eq!(part_of(&score, Kind::Effect).grade, Some(2));
    assert_eq!(part_of(&score, Kind::Reliable).grade, Some(5));
    assert_eq!(part_of(&score, Kind::Fast).grade, Some(5));
    assert_eq!(part_of(&score, Kind::Fits).grade, Some(5));
    assert_eq!(score.grade, Some(3));
    assert_eq!(score.cap, Some(Cap::Weakest));
}

#[test]
fn speed_on_tool_events_grades_the_slow_end_against_its_cuts() {
    let table = [
        (299, 5),
        (300, 4),
        (999, 4),
        (1_000, 3),
        (1_999, 3),
        (2_000, 2),
        (4_999, 2),
        (5_000, 1),
        (60_000, 1),
    ];
    for event in ["before-tool", "after-tool"] {
        for (took, want) in table {
            let part = paced(event, took, 0, 20);
            assert_eq!(part.grade, Some(want), "{event} {took}ms");
            assert_eq!(part.why, Why::Said);
        }
    }
}

#[test]
fn speed_off_tool_events_gets_looser_cuts() {
    let table = [
        (999, 5),
        (1_000, 4),
        (1_999, 4),
        (2_000, 3),
        (4_999, 3),
        (5_000, 2),
        (9_999, 2),
        (10_000, 1),
    ];
    for event in ["start", "prompt", "stop"] {
        for (took, want) in table {
            let part = paced(event, took, 0, 20);
            assert_eq!(part.grade, Some(want), "{event} {took}ms");
        }
    }
}

#[test]
fn speed_advises_faster_only_at_three_or_below() {
    assert_eq!(paced("before-tool", 299, 0, 20).advice, None);
    assert_eq!(paced("before-tool", 999, 0, 20).advice, None);
    assert_eq!(
        paced("before-tool", 1_000, 0, 20).advice,
        Some(Advice::Faster)
    );
    assert_eq!(
        paced("before-tool", 9_000, 0, 20).advice,
        Some(Advice::Faster)
    );
}

#[test]
fn a_slow_end_at_eighty_percent_of_the_deadline_caps_speed_at_two() {
    let part = paced("start", 800, 1, 20);
    assert_eq!(part.grade, Some(2));
    assert_eq!(part.advice, Some(Advice::Deadline));
    assert!((part.share.unwrap() - 0.8).abs() < 1e-9);

    let part = paced("start", 790, 1, 20);
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.advice, None);
    assert!((part.share.unwrap() - 0.79).abs() < 1e-9);

    let part = paced("before-tool", 4_000, 5, 20);
    assert_eq!(part.grade, Some(2));
    assert_eq!(part.advice, Some(Advice::Deadline));
}

#[test]
fn speed_needs_ten_timed_calls() {
    let few = paced("before-tool", 100, 0, 9);
    assert_eq!(few.grade, None);
    assert_eq!(few.why, Why::Few);
    assert_eq!(few.advice, None);
    let enough = paced("before-tool", 100, 0, 10);
    assert_eq!(enough.grade, Some(5));
}

#[test]
fn calls_without_a_time_do_not_count_as_timed_for_speed() {
    let mut runs = over(20, 8, "before-tool", None);
    for one in runs.iter_mut().take(11) {
        one.took_ms = None;
    }
    let part = part_of(&judged(runs, &asking("before-tool")), Kind::Fast);
    assert_eq!(part.grade, None);
    assert_eq!(part.why, Why::Few);
}

#[test]
fn speaking_where_it_should_not_costs_two() {
    let mut declared = asking("before-tool");
    declared.speaks = Some(true);
    let part = fitted(quiet(), &declared);
    assert_eq!(part.grade, Some(3));
    assert_eq!(part.why, Why::Speaks);
}

#[test]
fn a_hook_that_declares_nothing_amiss_fits_at_five() {
    let part = fitted(quiet(), &asking("before-tool"));
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);
    assert_eq!((part.count, part.name, part.advice), (None, None, None));
}

#[test]
fn five_acts_all_in_one_family_for_any_tool_cost_one() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    let mut runs = quiet();
    for one in &mut runs {
        one.tool = Some("Bash".into());
    }
    for one in runs.iter_mut().take(5) {
        one.code = Some(2);
    }
    let part = fitted(runs.clone(), &declared);
    assert_eq!(part.grade, Some(4));
    assert_eq!(part.why, Why::Narrow);
    assert_eq!(part.name.as_deref(), Some("shell"));

    runs[0].code = None;
    let part = fitted(runs.clone(), &declared);
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);

    runs[0].code = Some(2);
    let part = fitted(runs, &asking("before-tool"));
    assert_eq!(part.grade, Some(5));
}

#[test]
fn five_acts_across_two_families_cost_nothing() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    let mut runs = quiet();
    for (i, one) in runs.iter_mut().take(6).enumerate() {
        one.tool = Some(if i % 2 == 0 { "Bash" } else { "Edit" }.into());
        one.code = Some(2);
    }
    let part = fitted(runs, &declared);
    assert_eq!(part.grade, Some(5));
}

#[test]
fn a_silent_agent_costs_one_and_the_first_is_named() {
    let mut declared = asking("before-tool");
    declared.silent = vec!["gemini".into(), "claude".into()];
    let part = fitted(quiet(), &declared);
    assert_eq!(part.grade, Some(4));
    assert_eq!(part.why, Why::Silent);
    assert_eq!(part.name.as_deref(), Some("gemini"));
    assert_eq!(part.advice, None);
}

#[test]
fn a_call_nobody_asked_for_in_the_last_week_costs_one_and_names_the_agent() {
    for outcome in [Outcome::NotAllowed, Outcome::Unregistered] {
        let mut runs = quiet();
        let mut one = call(back(DAY), "before-tool", None);
        one.agent = "gemini".into();
        one.outcome = outcome;
        one.took_ms = None;
        runs.push(one);
        let part = fitted(runs, &asking("before-tool"));
        assert_eq!(part.grade, Some(4), "{outcome:?}");
        assert_eq!(part.why, Why::Unasked);
        assert_eq!(part.name.as_deref(), Some("gemini"));
    }
}

#[test]
fn an_unasked_call_older_than_a_week_costs_nothing() {
    let mut runs = quiet();
    let mut one = call(back(8 * DAY), "before-tool", None);
    one.outcome = Outcome::NotAllowed;
    runs.push(one);
    let part = fitted(runs, &asking("before-tool"));
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);
}

#[test]
fn the_latest_unasked_call_names_its_agent() {
    let mut runs = quiet();
    for (agent, secs) in [("gemini", 3 * DAY), ("claude", DAY)] {
        let mut one = call(back(secs), "before-tool", None);
        one.agent = agent.into();
        one.outcome = Outcome::NotAllowed;
        runs.push(one);
    }
    let part = fitted(runs, &asking("before-tool"));
    assert_eq!(part.name.as_deref(), Some("claude"));
}

#[test]
fn an_answer_of_two_in_an_after_tool_hook_costs_one_and_counts_them() {
    let mut runs = over(100, 8, "after-tool", None);
    for one in runs.iter_mut().take(3) {
        one.code = Some(2);
    }
    let part = fitted(runs.clone(), &asking("after-tool"));
    assert_eq!(part.grade, Some(4));
    assert_eq!(part.why, Why::Deaf);
    assert_eq!(part.count, Some(3));

    runs[0].outcome = Outcome::Failed;
    runs[1].outcome = Outcome::Failed;
    runs[2].outcome = Outcome::Failed;
    let part = fitted(runs, &asking("after-tool"));
    assert_eq!(part.grade, Some(5));
}

#[test]
fn an_answer_of_two_in_a_hook_that_is_heard_is_not_deaf() {
    for event in ["before-tool", "stop"] {
        let mut runs = over(100, 8, event, None);
        runs[0].code = Some(2);
        let part = fitted(runs, &asking(event));
        assert_eq!(part.grade, Some(5), "{event}");
    }
}

#[test]
fn a_hook_working_beside_the_agents_own_costs_one() {
    let mut declared = asking("before-tool");
    declared.beside = Some(true);
    let part = fitted(quiet(), &declared);
    assert_eq!(part.grade, Some(4));
    assert_eq!(part.why, Why::Beside);
}

#[test]
fn what_it_declares_is_only_a_cost_when_it_says_yes() {
    let mut declared = asking("before-tool");
    declared.speaks = Some(false);
    declared.beside = Some(false);
    let part = fitted(quiet(), &declared);
    assert_eq!(part.grade, Some(5));
    assert_eq!(part.why, Why::All);
}

#[test]
fn the_why_is_the_first_deduction_in_its_fixed_order() {
    let mut declared = asking("before-tool");
    declared.silent = vec!["gemini".into()];
    declared.beside = Some(true);
    let mut runs = quiet();
    let mut one = call(back(DAY), "before-tool", None);
    one.outcome = Outcome::NotAllowed;
    runs.push(one);
    let part = fitted(runs.clone(), &declared);
    assert_eq!(part.grade, Some(2));
    assert_eq!(part.why, Why::Silent);
    assert_eq!(part.advice, Some(Advice::Verify));

    declared.speaks = Some(true);
    let part = fitted(runs, &declared);
    assert_eq!(part.grade, Some(1));
    assert_eq!(part.why, Why::Speaks);
    assert_eq!(part.advice, None);
}

#[test]
fn fits_never_falls_below_one() {
    let mut declared = asking("before-tool");
    declared.tools = "any".into();
    declared.speaks = Some(true);
    declared.silent = vec!["gemini".into()];
    declared.beside = Some(true);
    let mut runs = quiet();
    for one in &mut runs {
        one.tool = Some("Bash".into());
    }
    for one in runs.iter_mut().take(5) {
        one.code = Some(2);
    }
    let mut unasked = call(back(DAY), "before-tool", None);
    unasked.outcome = Outcome::NotAllowed;
    runs.push(unasked);
    let part = fitted(runs, &declared);
    assert_eq!(part.grade, Some(1));
    assert_eq!(part.why, Why::Speaks);
}

#[test]
fn a_part_with_no_grade_leaves_its_weight_to_the_others() {
    let score = judged(after_tool_with(1_500, 0), &asking("after-tool"));
    assert_eq!(part_of(&score, Kind::Effect).grade, None);
    assert_eq!(part_of(&score, Kind::Reliable).grade, Some(5));
    assert_eq!(part_of(&score, Kind::Fast).grade, Some(3));
    assert_eq!(part_of(&score, Kind::Fits).grade, Some(5));
    assert_eq!(score.grade, Some(4));
    assert_eq!(score.cap, None);
}

#[test]
fn a_weighted_mean_that_lands_on_a_half_rounds_up() {
    let mut runs = over(101, 8, "before-tool", None);
    for (i, one) in runs.iter_mut().enumerate() {
        one.tool = Some("Bash".into());
        one.took_ms = Some(1_500);
        if i == 0 {
            one.outcome = Outcome::NoInterpreter;
            one.took_ms = None;
        }
    }
    runs[1].code = Some(2);
    let mut declared = asking("before-tool");
    declared.speaks = Some(true);
    let score = judged(runs, &declared);
    let grades: Vec<Option<u8>> = score.parts.iter().map(|one| one.grade).collect();
    assert_eq!(grades, vec![Some(3), Some(5), Some(3), Some(3)]);
    assert_eq!(score.grade, Some(4));
    assert_eq!(score.cap, None);
}

#[test]
fn a_secret_signal_caps_the_grade_at_one() {
    let mut declared = asking("after-tool");
    declared.signals = Some(vec![Signal::of(SignalKind::Secret)]);
    let score = judged(over(100, 8, "after-tool", None), &declared);
    assert_eq!(score.grade, Some(1));
    assert_eq!(score.cap, Some(Cap::Secret));
}

#[test]
fn a_fetched_signal_caps_the_grade_at_two() {
    let mut declared = asking("after-tool");
    declared.signals = Some(vec![Signal::of(SignalKind::Fetched)]);
    let score = judged(over(100, 8, "after-tool", None), &declared);
    assert_eq!(score.grade, Some(2));
    assert_eq!(score.cap, Some(Cap::Fetched));
}

#[test]
fn with_both_signals_the_secret_one_wins() {
    let mut declared = asking("after-tool");
    declared.signals = Some(vec![
        Signal::of(SignalKind::Fetched),
        Signal::of(SignalKind::Secret),
    ]);
    let score = judged(over(100, 8, "after-tool", None), &declared);
    assert_eq!(score.grade, Some(1));
    assert_eq!(score.cap, Some(Cap::Secret));
}

#[test]
fn network_credentials_and_third_party_signals_change_nothing() {
    let mut declared = asking("after-tool");
    declared.signals = Some(vec![
        Signal::of(SignalKind::Network),
        Signal::of(SignalKind::Credentials),
        Signal::of(SignalKind::ThirdParty),
    ]);
    let score = judged(over(100, 8, "after-tool", None), &declared);
    assert_eq!(score.grade, Some(5));
    assert_eq!(score.cap, None);
    assert_eq!(score.signals.as_ref().map(Vec::len), Some(3));
}

#[test]
fn a_cap_that_did_not_lower_the_grade_is_not_named() {
    let mut runs = after_tool_with(3_000, 4);
    for one in &mut runs {
        one.tool = None;
    }
    let mut declared = asking("after-tool");
    declared.speaks = Some(true);
    declared.beside = Some(true);
    let plain = judged(runs.clone(), &declared);
    assert_eq!(plain.grade, Some(2));
    assert_eq!(plain.cap, None);
    declared.signals = Some(vec![Signal::of(SignalKind::Fetched)]);
    let capped = judged(runs, &declared);
    assert_eq!(capped.grade, Some(2));
    assert_eq!(capped.cap, None);
}

#[test]
fn the_weakest_part_caps_at_one_above_it() {
    let runs = after_tool_with(50, 20);
    let score = judged(runs, &asking("after-tool"));
    assert_eq!(part_of(&score, Kind::Reliable).grade, Some(1));
    assert_eq!(score.grade, Some(2));
    assert_eq!(score.cap, Some(Cap::Weakest));
}

#[test]
fn a_signal_that_ties_with_the_weakest_cap_is_named_first() {
    let runs = after_tool_with(50, 20);
    let mut declared = asking("after-tool");
    declared.signals = Some(vec![Signal::of(SignalKind::Fetched)]);
    let score = judged(runs, &declared);
    assert_eq!(score.grade, Some(2));
    assert_eq!(score.cap, Some(Cap::Fetched));
}

#[test]
fn signals_that_nobody_looked_for_are_null_and_none_found_is_an_empty_list() {
    let looked = |signals: Option<Vec<Signal>>| {
        let mut declared = asking("after-tool");
        declared.signals = signals;
        let score = judged(over(100, 8, "after-tool", None), &declared);
        serde_json::to_value(&score).unwrap()
    };
    assert!(looked(None)["signals"].is_null());
    assert_eq!(looked(Some(vec![]))["signals"], serde_json::json!([]));
}

#[test]
fn a_score_serializes_in_camel_case_with_the_wait_and_the_enums() {
    let json = serde_json::to_value(judged(
        over(50, 8, "before-tool", None),
        &asking("before-tool"),
    ))
    .unwrap();
    assert!(json["grade"].is_null());
    assert_eq!(json["wait"]["hours"], 50);
    assert_eq!(json["wait"]["ofHours"], 8);
    assert_eq!(json["wait"]["calls"], 50);
    assert_eq!(json["wait"]["ofCalls"], 100);
    assert!(json["before"].is_null());
    assert!(json["cap"].is_null());
    assert!(json["since"].is_string());
    let kinds: Vec<&str> = json["parts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| one["kind"].as_str().unwrap())
        .collect();
    assert_eq!(kinds, vec!["reliable", "effect", "fast", "fits"]);
}

#[test]
fn the_enums_serialize_in_camel_case() {
    let mut declared = asking("before-tool");
    declared.signals = Some(vec![Signal::of(SignalKind::ThirdParty)]);
    let json = serde_json::to_value(judged(over(500, 8, "before-tool", None), &declared)).unwrap();
    assert_eq!(json["cap"], "weakest");
    assert_eq!(json["grade"], 3);
    assert_eq!(json["signals"][0]["kind"], "thirdParty");
    assert_eq!(json["signals"][0]["level"], "medium");
    assert_eq!(json["parts"][1]["why"], "never");
    assert_eq!(json["parts"][1]["advice"], "leave");
}

#[test]
fn optional_fields_of_a_part_are_left_out_when_they_are_none() {
    let json = serde_json::to_value(judged(
        over(100, 8, "after-tool", None),
        &asking("after-tool"),
    ))
    .unwrap();
    let reliable = json["parts"][0].as_object().unwrap();
    for key in ["count", "of", "share", "name", "to"] {
        assert!(!reliable.contains_key(key), "{key}");
    }
    assert_eq!(reliable["why"], "all");
    assert!(reliable["advice"].is_null());
    assert_eq!(reliable["grade"], 5);

    let mut runs = over(500, 8, "before-tool", None);
    for one in &mut runs {
        one.took_ms = Some(2_500);
    }
    let json = serde_json::to_value(judged(runs, &asking("before-tool"))).unwrap();
    let effect = json["parts"][1].as_object().unwrap();
    assert_eq!(effect["count"], 500);
    assert!(!effect.contains_key("of"));
    assert!(!effect.contains_key("to"));
}

#[test]
fn a_meter_carries_the_score_only_when_something_declared() {
    let runs = over(100, 8, "after-tool", Some("aaa"));
    let none = crate::hook_meter::measured_with(
        &Calls::of(&runs),
        now(),
        &jiff::tz::TimeZone::UTC,
        &|_| None,
    );
    assert_eq!(none[0].score, None);
    let some = crate::hook_meter::measured_with(
        &Calls::of(&runs),
        now(),
        &jiff::tz::TimeZone::UTC,
        &|hook| {
            (hook == "guard.sh").then(|| {
                let mut declared = asking("after-tool");
                declared.version = Some("aaa".into());
                declared
            })
        },
    );
    let score = some[0].score.as_ref().unwrap();
    assert_eq!(score.grade, Some(5));
    assert_eq!(score.since, Some(back(8 * DAY)));
}

#[test]
fn the_version_before_is_graded_on_its_own_event() {
    let mut runs = over(120, 8, "prompt", Some("aaaaaaaaaaaa"));
    for one in &mut runs {
        one.took_ms = Some(1_500);
    }
    let declared = Declared {
        version: Some("bbbbbbbbbbbb".into()),
        ..asking("before-tool")
    };
    assert_eq!(judged(runs, &declared).before, Some(5));
}

#[test]
fn acts_on_calls_without_a_tool_are_on_one_tool_left_unnamed() {
    let mut runs = over(120, 8, "before-tool", None);
    for one in runs.iter_mut().take(5) {
        one.code = Some(2);
    }
    let part = effect_of(runs, &asking("before-tool"));
    assert_eq!(part.why, Why::On);
    assert_eq!(part.name, None);
}

#[test]
fn lines_that_never_named_a_version_belong_to_the_one_declared() {
    let runs = over(120, 8, "after-tool", None);
    let declared = Declared {
        version: Some("bbbbbbbbbbbb".into()),
        ..asking("after-tool")
    };
    let score = judged(runs, &declared);
    assert!(score.grade.is_some());
    assert_eq!(score.before, None);
}

#[test]
fn antigravity_call_mcp_tool_is_of_the_mcp_family() {
    assert_eq!(family("call_mcp_tool"), Some("mcp"));
    assert_eq!(family("call_mcp_tools"), None);
}
