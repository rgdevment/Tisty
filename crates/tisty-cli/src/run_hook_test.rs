use super::*;

fn yes(agents: &[&str]) -> HookYes {
    HookYes {
        print: String::new(),
        name: "guard.sh".into(),
        script: String::new(),
        event: BEFORE_TOOL.into(),
        tools: "shell".into(),
        timeout: 5,
        agents: agents.iter().map(|one| (*one).to_string()).collect(),
    }
}

#[test]
fn only_the_flagged_name_and_agent_are_asked() {
    let said = |all: &[&str]| {
        asked(&all.iter().map(|one| (*one).to_string()).collect::<Vec<_>>())
            .map(|one| (one.name, one.agent, one.distro))
    };
    assert_eq!(
        said(&["--name", "guard.sh", "--agent", "codex"]),
        Some(("guard.sh".into(), "codex".into(), None))
    );
    assert_eq!(said(&["guard.sh", "codex"]), None);
    assert_eq!(said(&["--name", "guard.sh"]), None);
    assert_eq!(said(&["--agent", "codex", "--name", "guard.sh"]), None);
}

#[test]
fn a_hook_answers_only_for_the_agents_it_was_registered_with() {
    let heard = Heard::read(b"{}");
    assert_eq!(speaker("codex", &heard, &yes(&["claude-code"])), None);
    assert_eq!(
        speaker("codex", &heard, &yes(&["codex"])),
        Some(Client::Codex)
    );
    assert_eq!(speaker("qwen", &heard, &yes(&["qwen"])), Some(Client::Qwen));
    assert_eq!(
        speaker("factory", &heard, &yes(&["factory"])),
        Some(Client::Factory)
    );
}

#[test]
fn inside_cursor_claude_codes_entry_answers_as_cursor_and_never_twice() {
    let heard = Heard::read(br#"{"cursor_version":"1.0"}"#);
    assert_eq!(
        speaker(CLAUDE_CODE, &heard, &yes(&[CLAUDE_CODE])),
        Some(Client::Cursor)
    );
    assert_eq!(
        speaker(CLAUDE_CODE, &heard, &yes(&[CLAUDE_CODE, CURSOR])),
        None
    );
}

#[test]
fn a_silent_block_still_says_which_hook_stopped_it() {
    assert_eq!(
        reason("  ", "The hook guard.sh stopped this call."),
        "The hook guard.sh stopped this call."
    );
    assert_eq!(
        reason("no rm", "The hook guard.sh stopped this call."),
        "no rm"
    );
}

fn words(all: &[&str]) -> Vec<String> {
    all.iter().map(|one| (*one).to_string()).collect()
}

#[test]
fn a_wsl_distro_is_asked_only_with_all_six_arguments() {
    let said = |all: &[&str]| asked(&words(all)).map(|one| (one.name, one.agent, one.distro));
    assert_eq!(
        said(&["--name", "g.sh", "--agent", "codex", "--wsl", "abc-12"]),
        Some(("g.sh".into(), "codex".into(), Some("abc-12".into())))
    );
    assert_eq!(
        said(&["--name", "g.sh", "--agent", "codex"]),
        Some(("g.sh".into(), "codex".into(), None))
    );
    assert_eq!(said(&["--name", "g.sh", "--agent", "codex", "--wsl"]), None);
    assert_eq!(
        said(&["--name", "g.sh", "--agent", "codex", "--other", "abc-12"]),
        None
    );
    assert_eq!(
        said(&["--wsl", "abc-12", "--name", "g.sh", "--agent", "codex"]),
        None
    );
    assert_eq!(
        said(&[
            "--name", "g.sh", "--agent", "codex", "--wsl", "abc-12", "--more"
        ]),
        None
    );
}

fn at_cache() -> (tempfile::TempDir, Paths) {
    let tmp = tempfile::tempdir().unwrap();
    let paths = Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    (tmp, paths)
}

fn cache_in(tmp: &tempfile::TempDir) -> Paths {
    Paths::new(tmp.path().join("data"), tmp.path().join("config"))
}

#[test]
fn the_payload_flag_alone_decides_when_the_agent_sends_it() {
    let (_tmp, paths) = at_cache();
    let active = Heard::read(br#"{"stop_hook_active":true,"session_id":"s1"}"#);
    let fresh = Heard::read(br#"{"stop_hook_active":false,"session_id":"s1"}"#);
    for _ in 0..3 {
        assert!(!hands_back(&paths, &active, "g.sh"));
        assert!(hands_back(&paths, &fresh, "g.sh"));
    }
}

#[test]
fn without_the_flag_a_session_alternates_per_hook_handing_back_then_letting_go() {
    let (_tmp, paths) = at_cache();
    let heard = Heard::read(br#"{"session_id":"s1"}"#);
    let outcomes: Vec<bool> = (0..5).map(|_| hands_back(&paths, &heard, "g.sh")).collect();
    assert_eq!(outcomes, [true, false, true, false, true]);
}

#[test]
fn each_hook_and_each_session_alternates_on_its_own() {
    let (_tmp, paths) = at_cache();
    let one = Heard::read(br#"{"session_id":"s1"}"#);
    let two = Heard::read(br#"{"session_id":"s2"}"#);
    assert!(hands_back(&paths, &one, "a.sh"));
    assert!(hands_back(&paths, &one, "b.sh"));
    assert!(hands_back(&paths, &two, "a.sh"));
    assert!(!hands_back(&paths, &one, "a.sh"));
    assert!(!hands_back(&paths, &one, "b.sh"));
    assert!(!hands_back(&paths, &two, "a.sh"));
}

#[test]
fn with_neither_the_flag_nor_a_session_it_never_hands_back() {
    let (_tmp, paths) = at_cache();
    let heard = Heard::read(b"{}");
    for _ in 0..3 {
        assert!(!hands_back(&paths, &heard, "g.sh"));
    }
    assert!(!hands_back(&paths, &Heard::read(b"not json"), "g.sh"));
}

#[test]
fn the_alternation_survives_between_runs_in_the_same_cache() {
    let (tmp, paths) = at_cache();
    let heard = Heard::read(br#"{"session_id":"s9"}"#);
    assert!(hands_back(&paths, &heard, "g.sh"));
    assert!(!hands_back(&cache_in(&tmp), &heard, "g.sh"));
}

#[test]
fn a_silent_hand_back_says_which_hook_did_it() {
    let silent = "The hook guard.sh handed this turn back.";
    assert_eq!(reason("", silent), silent);
    assert_eq!(reason("fix the tests", silent), "fix the tests");
    let long = "x".repeat(REASON_AT_MOST + 50);
    assert_eq!(reason(&long, silent).chars().count(), REASON_AT_MOST);
}

fn ran(code: i32) -> hook_run::Ran {
    hook_run::Ran {
        code: Some(code),
        said: "again".to_string(),
        said_more: false,
        timed_out: false,
        took: Duration::ZERO,
    }
}

#[test]
fn a_continuation_that_passes_clears_the_hand_back_so_the_next_block_hands_back_again() {
    let (_tmp, paths) = at_cache();
    let heard = Heard::read(br#"{"session_id":"s1"}"#);
    let said = |code| turn_ended(Client::ClaudeCode, &paths, &heard, "g.sh", &ran(code));
    assert!(said(2).is_some());
    assert_eq!(said(0), None);
    let_go(paths.cache(), &heard, "g.sh");
    assert!(said(2).is_some());
    assert_eq!(said(2), None);
    assert!(said(2).is_some());
}

#[test]
fn a_pass_clears_nothing_when_the_agent_sends_the_flag_or_no_session() {
    let (_tmp, paths) = at_cache();
    let flagged = Heard::read(br#"{"session_id":"s1","stop_hook_active":false}"#);
    assert!(handed_marker(paths.cache(), &flagged, "g.sh").is_none());
    let bare = Heard::read(b"{}");
    assert!(handed_marker(paths.cache(), &bare, "g.sh").is_none());
    let plain = Heard::read(br#"{"session_id":"s1"}"#);
    assert!(handed_marker(paths.cache(), &plain, "g.sh").is_some());
    assert_eq!(
        turn_ended(Client::ClaudeCode, &paths, &flagged, "g.sh", &ran(0)),
        None
    );
}

#[test]
fn a_yes_to_a_copilot_home_lets_copilot_run_the_hook() {
    assert!(said_yes(&yes(&["copilot@work"]), "copilot"));
    assert!(said_yes(&yes(&["codex", "copilot@work"]), "copilot"));
    assert!(said_yes(&yes(&["copilot"]), "copilot"));
    assert!(said_yes(&yes(&["copilot@work"]), "copilot@work"));
}

#[test]
fn a_yes_to_another_agent_or_home_never_lets_copilot_run_it() {
    assert!(!said_yes(&yes(&[]), "copilot"));
    assert!(!said_yes(&yes(&["codex"]), "copilot"));
    assert!(!said_yes(&yes(&["codex@work"]), "copilot"));
    assert!(!said_yes(&yes(&["copilot-x@work"]), "copilot"));
    assert!(!said_yes(&yes(&["copilot@work"]), "copilot@home"));
    assert!(!said_yes(&yes(&["copilot@work"]), "codex"));
}

#[test]
fn copilot_speaks_for_a_hook_registered_only_in_an_extra_home() {
    let heard = Heard::read(b"{}");
    assert_eq!(
        speaker("copilot", &heard, &yes(&["copilot@work"])),
        Some(Client::Copilot)
    );
    assert_eq!(speaker("copilot", &heard, &yes(&["codex@work"])), None);
}

fn ran_with(code: Option<i32>) -> hook_run::Ran {
    hook_run::Ran {
        code,
        said: String::new(),
        said_more: false,
        timed_out: false,
        took: Duration::ZERO,
    }
}

#[test]
fn right_after_birth_the_script_gets_its_full_time() {
    assert_eq!(budget(Instant::now(), 5), Duration::from_secs(5));
    assert_eq!(budget(Instant::now(), 30), Duration::from_secs(30));
}

#[test]
fn a_call_born_long_ago_gets_what_is_left_and_then_nothing() {
    let born = Instant::now() - Duration::from_secs(5);
    let left = budget(born, 5);
    assert!(left <= Duration::from_millis(200), "{left:?}");
    assert!(left > Duration::from_millis(50), "{left:?}");
    let older = Instant::now() - Duration::from_secs(6);
    assert_eq!(budget(older, 5), Duration::ZERO);
    let gone = Instant::now() - Duration::from_secs(60);
    assert_eq!(budget(gone, 5), Duration::ZERO);
}

#[test]
fn only_exit_zero_and_two_are_answers() {
    assert!(answered_as_written(&ran_with(Some(0))));
    assert!(answered_as_written(&ran_with(Some(2))));
    assert!(!answered_as_written(&ran_with(Some(1))));
    assert!(!answered_as_written(&ran_with(None)));
}

#[test]
fn a_script_with_only_whitespace_or_nothing_to_say_is_not_spoken() {
    assert_eq!(spoken(""), None);
    assert_eq!(spoken(" \n\t "), None);
    assert_eq!(reason("  \n", "stand-in"), "stand-in");
}

#[test]
fn a_script_with_words_is_spoken_as_written() {
    assert_eq!(spoken("no rm here\n").as_deref(), Some("no rm here\n"));
    assert_eq!(reason("no rm here", "stand-in"), "no rm here");
}
