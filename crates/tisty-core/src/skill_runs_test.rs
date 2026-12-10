use super::*;

fn at(text: &str) -> jiff::Timestamp {
    text.parse().unwrap()
}

fn run_of(when: &str, skill: &str, by: By) -> SkillRun {
    SkillRun::of(at(when), "claude-code", skill, by).unwrap()
}

fn days_in(cache: &Path) -> Vec<String> {
    let mut all: Vec<String> = std::fs::read_dir(cache.join(FOLDER))
        .unwrap()
        .flatten()
        .map(|one| one.file_name().to_string_lossy().to_string())
        .collect();
    all.sort();
    all
}

#[test]
fn a_kept_run_is_read_back() {
    let cache = tempfile::tempdir().unwrap();
    let run = run_of("2026-01-01T10:00:00Z", "tisty-handoff", By::Agent);
    assert!(kept(cache.path(), &run));
    assert_eq!(
        read(cache.path(), at("2026-01-01T00:00:00Z")),
        vec![run.clone()]
    );
    assert!(read(cache.path(), at("2026-01-02T00:00:00Z")).is_empty());
}

#[test]
fn who_used_it_is_written_as_agent_or_person() {
    let cache = tempfile::tempdir().unwrap();
    kept(
        cache.path(),
        &run_of("2026-01-01T10:00:00Z", "one", By::Agent),
    );
    kept(
        cache.path(),
        &run_of("2026-01-01T11:00:00Z", "two", By::Person),
    );
    let text = std::fs::read_to_string(cache.path().join(FOLDER).join("2026-01-01.jsonl")).unwrap();
    let lines: Vec<serde_json::Value> = text
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(lines[0]["by"], "agent");
    assert_eq!(lines[1]["by"], "person");
    assert_eq!(lines[0]["v"], 1);
    assert_eq!(lines[0]["agent"], "claude-code");
    assert_eq!(lines[0]["skill"], "one");
}

#[test]
fn a_long_name_is_cut_to_128_characters() {
    let long = "a".repeat(300);
    let run = SkillRun::of(at("2026-01-01T10:00:00Z"), "claude-code", &long, By::Agent).unwrap();
    assert_eq!(run.skill.len(), 128);
    let agent = SkillRun::of(at("2026-01-01T10:00:00Z"), &long, "x", By::Agent).unwrap();
    assert_eq!(agent.agent.len(), 128);
}

#[test]
fn odd_characters_are_dropped_and_the_allowed_ones_stay() {
    let run = SkillRun::of(
        at("2026-01-01T10:00:00Z"),
        "claude-code",
        "my plugin:re view_2.0@x-y\n\"é<>",
        By::Person,
    )
    .unwrap();
    assert_eq!(run.skill, "myplugin:review_2.0@x-y");
}

#[test]
fn a_leading_slash_is_trimmed() {
    let run = SkillRun::of(at("2026-01-01T10:00:00Z"), "a", "/review", By::Person).unwrap();
    assert_eq!(run.skill, "review");
    let spaced = SkillRun::of(at("2026-01-01T10:00:00Z"), "a", "  /review ", By::Person).unwrap();
    assert_eq!(spaced.skill, "review");
}

#[test]
fn a_name_that_is_empty_or_only_junk_is_no_run() {
    for said in ["", "   ", "/", "///", "ñ ü é", "<>!\"'"] {
        assert_eq!(
            SkillRun::of(at("2026-01-01T10:00:00Z"), "a", said, By::Agent),
            None,
            "{said:?}"
        );
    }
}

#[test]
fn reading_leaves_out_what_came_before_the_moment_asked() {
    let cache = tempfile::tempdir().unwrap();
    let early = run_of("2026-01-01T08:00:00Z", "early", By::Agent);
    let late = run_of("2026-01-01T20:00:00Z", "late", By::Person);
    let next = run_of("2026-01-02T08:00:00Z", "next", By::Agent);
    for one in [&next, &late, &early] {
        kept(cache.path(), one);
    }
    assert_eq!(
        read(cache.path(), at("2026-01-01T00:00:00Z")),
        vec![early, late.clone(), next.clone()]
    );
    assert_eq!(
        read(cache.path(), at("2026-01-01T12:00:00Z")),
        vec![late, next]
    );
}

#[test]
fn two_runs_on_one_day_are_two_lines_in_one_file() {
    let cache = tempfile::tempdir().unwrap();
    kept(
        cache.path(),
        &run_of("2026-01-01T10:00:00Z", "a", By::Agent),
    );
    kept(
        cache.path(),
        &run_of("2026-01-01T10:00:10Z", "a", By::Agent),
    );
    assert_eq!(days_in(cache.path()), ["2026-01-01.jsonl"]);
    let text = std::fs::read_to_string(cache.path().join(FOLDER).join("2026-01-01.jsonl")).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert_eq!(read(cache.path(), at("2026-01-01T00:00:00Z")).len(), 2);
}

#[test]
fn a_new_day_file_prunes_the_ones_older_than_thirty_days() {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    for day in ["2026-02-01", "2026-02-20", "2026-02-27"] {
        std::fs::write(folder.join(format!("{day}.jsonl")), "{}\n").unwrap();
    }
    std::fs::write(folder.join("notes.txt"), "mine").unwrap();

    kept(
        cache.path(),
        &run_of("2026-03-05T10:00:00Z", "new", By::Agent),
    );

    assert_eq!(
        days_in(cache.path()),
        [
            "2026-02-20.jsonl",
            "2026-02-27.jsonl",
            "2026-03-05.jsonl",
            "notes.txt"
        ]
    );
    let all = read(cache.path(), at("2026-03-05T00:00:00Z"));
    assert_eq!(all.len(), 1);
    assert_eq!(all[0].skill, "new");
}

#[test]
fn a_second_run_on_the_same_day_does_not_prune() {
    let cache = tempfile::tempdir().unwrap();
    kept(
        cache.path(),
        &run_of("2026-03-05T10:00:00Z", "a", By::Agent),
    );
    let folder = cache.path().join(FOLDER);
    std::fs::write(folder.join("2026-01-01.jsonl"), "{}\n").unwrap();
    kept(
        cache.path(),
        &run_of("2026-03-05T11:00:00Z", "b", By::Agent),
    );
    assert!(days_in(cache.path()).contains(&"2026-01-01.jsonl".to_string()));
}

#[test]
fn sweeping_prunes_old_day_files_without_writing_any_run() {
    let cache = tempfile::tempdir().unwrap();
    let folder = cache.path().join(FOLDER);
    std::fs::create_dir_all(&folder).unwrap();
    for day in ["2026-01-01", "2026-02-27"] {
        std::fs::write(folder.join(format!("{day}.jsonl")), "{}\n").unwrap();
    }

    swept(cache.path(), at("2026-03-05T10:00:00Z"));

    assert_eq!(days_in(cache.path()), ["2026-02-27.jsonl"]);
}

#[test]
fn sweeping_a_cache_without_the_folder_does_nothing() {
    let cache = tempfile::tempdir().unwrap();
    swept(cache.path(), at("2026-03-05T10:00:00Z"));
    assert!(!cache.path().join(FOLDER).exists());
}

fn written(cache: &Path, runs: &[SkillRun]) {
    for one in runs {
        assert!(kept(cache, one));
    }
}

fn skills_of(runs: &[SkillRun]) -> Vec<&str> {
    runs.iter().map(|one| one.skill.as_str()).collect()
}

#[test]
fn two_identical_runs_fifty_milliseconds_apart_read_back_as_the_earlier_one() {
    let cache = tempfile::tempdir().unwrap();
    let first = run_of("2026-01-01T10:00:00Z", "review", By::Agent);
    let second = run_of("2026-01-01T10:00:00.050Z", "review", By::Agent);
    written(cache.path(), &[first.clone(), second]);
    assert_eq!(read(cache.path(), at("2026-01-01T00:00:00Z")), vec![first]);
}

#[test]
fn one_message_naming_two_skills_reads_back_as_two_runs() {
    let cache = tempfile::tempdir().unwrap();
    let s1 = run_of("2026-01-01T10:00:00.000Z", "s1", By::Agent);
    let s2 = run_of("2026-01-01T10:00:00.100Z", "s2", By::Agent);
    let s1_again = run_of("2026-01-01T10:00:00.200Z", "s1", By::Agent);
    let s2_again = run_of("2026-01-01T10:00:00.300Z", "s2", By::Agent);
    written(cache.path(), &[s1.clone(), s2.clone(), s1_again, s2_again]);
    assert_eq!(read(cache.path(), at("2026-01-01T00:00:00Z")), vec![s1, s2]);
}

#[test]
fn the_same_skill_by_another_who_or_another_agent_stays() {
    let cache = tempfile::tempdir().unwrap();
    let agent = run_of("2026-01-01T10:00:00Z", "review", By::Agent);
    let person = run_of("2026-01-01T10:00:00Z", "review", By::Person);
    let other = SkillRun::of(at("2026-01-01T10:00:00Z"), "codex", "review", By::Agent).unwrap();
    written(
        cache.path(),
        &[agent.clone(), person.clone(), other.clone()],
    );
    let all = read(cache.path(), at("2026-01-01T00:00:00Z"));
    assert_eq!(all.len(), 3);
    for one in [agent, person, other] {
        assert!(all.contains(&one));
    }
}

#[test]
fn a_run_ten_seconds_after_the_kept_one_stays_and_a_hair_before_does_not() {
    let cache = tempfile::tempdir().unwrap();
    let first = run_of("2026-01-01T10:00:00Z", "a", By::Agent);
    let exactly = run_of("2026-01-01T10:00:10Z", "a", By::Agent);
    written(cache.path(), &[first.clone(), exactly.clone()]);
    assert_eq!(
        read(cache.path(), at("2026-01-01T00:00:00Z")),
        vec![first, exactly]
    );

    let cache = tempfile::tempdir().unwrap();
    let first = run_of("2026-01-01T10:00:00Z", "a", By::Agent);
    let early = run_of("2026-01-01T10:00:09.999Z", "a", By::Agent);
    written(cache.path(), &[first.clone(), early]);
    assert_eq!(read(cache.path(), at("2026-01-01T00:00:00Z")), vec![first]);
}

#[test]
fn a_run_is_compared_with_the_last_kept_one_not_the_last_seen() {
    let cache = tempfile::tempdir().unwrap();
    let t0 = run_of("2026-01-01T10:00:00Z", "a", By::Agent);
    let t6 = run_of("2026-01-01T10:00:06Z", "a", By::Agent);
    let t12 = run_of("2026-01-01T10:00:12Z", "a", By::Agent);
    written(cache.path(), &[t0.clone(), t6, t12.clone()]);
    assert_eq!(
        read(cache.path(), at("2026-01-01T00:00:00Z")),
        vec![t0, t12]
    );
}

#[test]
fn the_file_keeps_every_line_and_only_reading_tells_the_calls_apart() {
    let cache = tempfile::tempdir().unwrap();
    let run = run_of("2026-01-01T10:00:00Z", "a", By::Agent);
    written(cache.path(), &[run.clone(), run.clone(), run]);
    let text = std::fs::read_to_string(cache.path().join(FOLDER).join("2026-01-01.jsonl")).unwrap();
    assert_eq!(text.lines().count(), 3);
    let all = read(cache.path(), at("2026-01-01T00:00:00Z"));
    assert_eq!(skills_of(&all), ["a"]);
}
