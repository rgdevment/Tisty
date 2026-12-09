use super::*;
use jiff::ZonedDateTime as Zoned;

fn now() -> Zoned {
    "2026-12-08T12:00:00-03:00[America/Santiago]"
        .parse()
        .unwrap()
}

fn head() -> Head {
    Head {
        app: "1.56.0 · x86_64 · download · build abc".into(),
        system: "Windows 11".into(),
        runtime: "Tauri 2 · WebView 140 · schema 20".into(),
        up: Some("3 h 2 min".into()),
        last_update: "none recorded".into(),
        data: "usual folder".into(),
        sync: "none".into(),
        settings: "notices on".into(),
    }
}

fn line(when: &str, mark: char, gravity: &str, channel: &str, said: &str, facts: &str) -> String {
    let facts = if facts.is_empty() {
        String::new()
    } else {
        format!("  {facts}")
    };
    format!("{when}.000-03:00  {mark} 4242    {gravity:<5}  {channel:<8}  {said}{facts}\n")
}

#[test]
fn a_report_opens_with_its_format_and_one_line_per_subject() {
    let text = composed(&head(), "", &now(), &Hidden::default());
    let subjects: Vec<&str> = text
        .lines()
        .take(13)
        .map(|one| one.split(':').next().unwrap())
        .collect();
    assert_eq!(subjects[0], FORMAT);
    assert_eq!(
        &subjects[1..],
        [
            "app",
            "system",
            "runtime",
            "written",
            "up",
            "last update",
            "data",
            "sync",
            "agents",
            "last 24 h",
            "last panic",
            "settings"
        ]
    );
}

#[test]
fn warnings_are_grouped_by_shape_and_the_routine_only_counted() {
    let mut logs = String::new();
    for second in 10..15 {
        logs.push_str(&line(
            &format!("2026-12-08 10:00:{second}"),
            'h',
            "WARN",
            "hook",
            "a hook of the person's did not run as written",
            &format!("hook=secret-hook-{second}  why=timed-out  seconds=20"),
        ));
        logs.push_str(&line(
            &format!("2026-12-08 10:01:{second}"),
            'w',
            "NOTE",
            "sync",
            said::CARRY,
            "moved=no",
        ));
    }
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(
        text.contains("a hook of the person's did not run as written ×5 (24 h: 5)"),
        "{text}"
    );
    assert!(text.contains("     5  sync     a carry finished"), "{text}");
    assert!(!text.contains("secret-hook"), "{text}");
    assert!(text.contains("5 carries in 24 h"), "{text}");
    let tail = text.split("lines that are not routine ==").nth(1).unwrap();
    assert!(!tail.contains("a carry finished"), "{tail}");
    assert!(tail.contains("(the line above, 4 more times)"), "{tail}");
}

#[test]
fn a_word_that_only_looks_like_a_device_id_is_no_machine_and_a_real_id_is() {
    let logs = [
        line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "agent",
            "the door turned a tool away",
            r#"why="dev_server and dev_servers are not machines, dev_hevp3wf9 is""#,
        ),
        line(
            "2026-12-08 10:00:01",
            'w',
            "WARN",
            "store",
            "skipped",
            "distro=Ubuntu-Work",
        ),
    ]
    .concat();

    let text = composed(&head(), &logs, &now(), &Hidden::default());

    assert!(
        text.contains("dev_server and dev_servers are not machines"),
        "{text}"
    );
    assert!(!text.contains("hevp3wf9"), "{text}");
    assert!(text.contains("<machine> is"), "{text}");
    assert!(!text.contains("Ubuntu-Work"), "{text}");
    assert!(text.contains("distro=<distro>"), "{text}");
}

#[test]
fn places_people_and_machines_are_hidden() {
    let hidden = Hidden::default()
        .root(r"C:\Users\Canary\AppData\Roaming\tisty", "<data>")
        .root(r"C:\Users\Canary", "~")
        .user(Some("Canary".into()));
    let logs = [
        line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "store",
            "skipped",
            r#"at="C:\Users\···\AppData\Roaming\tisty\store\dev_hevp3wf9\active.tisty""#,
        ),
        line(
            "2026-12-08 10:00:01",
            'w',
            "WARN",
            "attach",
            "unread",
            r#"why="i/o at C:\\Users\\Canary\\.tisty\\config\\cloud\\onedrive-77a1-bb4f\\tree and E:\\Private\\plan.pdf for someone@example.com""#,
        ),
        line(
            "2026-12-08 10:00:02",
            'w',
            "ERROR",
            "window",
            "the window broke and stopped drawing",
            r#"kind="SyntaxError"  said="Unexpected token 'h', \"my secret task\" is not valid JSON""#,
        ),
        line(
            "2026-12-08 10:00:03",
            'w',
            "FATAL",
            "window",
            "panicked",
            r"at=C:\Users\runneradmin\.cargo\registry\src\index.crates.io-1949cf8c6b5b557f\tao-0.37.1\src\runner.rs:246",
        ),
        line(
            "2026-12-08 10:00:04",
            'd',
            "NOTE",
            "agent",
            "the door turned a tool away",
            "tool=my secret words  by=tool",
        ),
    ]
    .concat();
    let text = composed(&head(), &logs, &now(), &hidden);
    for canary in [
        "Canary",
        "canary",
        "hevp3wf9",
        "onedrive-77a1",
        "Private",
        "plan.pdf",
        "someone",
        "my secret",
        "runneradmin",
    ] {
        assert!(!text.contains(canary), "{canary} in\n{text}");
    }
    assert!(
        text.contains(r"<data>\store\<machine>\active.tisty"),
        "{text}"
    );
    assert!(
        text.contains(r"~\\.tisty\\config\\cloud\\<cloud>"),
        "{text}"
    );
    assert!(text.contains("<path>"), "{text}");
    assert!(!text.contains("example.com"), "{text}");
    assert!(text.contains("said=<withheld>"), "{text}");
    assert!(
        text.contains(r"<cargo>\tao-0.37.1\src\runner.rs:246"),
        "{text}"
    );
    assert!(text.contains("last 24 h: panics 1"), "{text}");
}

#[test]
fn what_the_engine_words_itself_is_kept() {
    assert!(engine_said("railed is not defined"));
    assert!(engine_said(
        "Cannot read properties of null (reading 'classList')"
    ));
    assert!(engine_said("Cannot access 'chosen' before initialization"));
    assert!(!engine_said(
        "Cannot access 'my words' before initialization"
    ));
    assert!(!engine_said("Buy milk tomorrow"));
}

#[test]
fn a_report_of_endless_trouble_still_fits_an_issue() {
    let mut logs = String::new();
    for at in 0..20_000 {
        logs.push_str(&line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "sync",
            "something odd",
            &format!("why=\"{}{}\"", "ñ".repeat(200), "x".repeat(at % 97)),
        ));
        logs.push_str(&line(
            "2026-12-08 10:00:00",
            'w',
            if at % 2 == 0 { "ERROR" } else { "WARN" },
            &format!("c{at}"),
            "a different thing",
            &format!("why=\"{}\"", "é".repeat(300)),
        ));
    }
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(text.len() <= MOST_BYTES, "{}", text.len());
    assert!(text.starts_with(FORMAT));
}

fn all_subjects() -> [&'static str; 12] {
    [
        "app:",
        "system:",
        "runtime:",
        "written:",
        "up:",
        "last update:",
        "data:",
        "sync:",
        "agents:",
        "last 24 h:",
        "last panic:",
        "settings:",
    ]
}

fn read_logs(paths: &crate::paths::Paths) -> String {
    crate::witness::kept_files(paths)
        .iter()
        .filter_map(|one| std::fs::read(one).ok())
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn nothing_a_person_or_a_client_wrote_survives_the_log_into_the_report() {
    use crate::witness::{self, Fact, channel};
    use std::path::PathBuf;

    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let paths = crate::paths::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    witness::opens(&paths, witness::mark::WINDOW);

    let account = tisty_platform::Identity::user_name(&tisty_platform::Current)
        .unwrap_or_else(|| "Zanzibar".into());
    let home = format!(r"C:\Users\{account}");
    let under_home = PathBuf::from(format!(r"{home}\Documents\CanaryProject\secret.pdf"));
    let under_data = paths.data().join("attachments").join("CanaryAttached.png");
    witness::warn(
        channel::ATTACH,
        "a file was left out",
        &[("at", Fact::Path(under_home.clone()))],
    );
    witness::warn(
        channel::ATTACH,
        "a file was left out of the data",
        &[("at", Fact::Path(under_data))],
    );
    witness::warn(
        channel::ATTACH,
        "a file was left out beyond the home",
        &[
            (
                "at",
                Fact::Path(PathBuf::from(r"E:\CanaryVault\secret.pdf")),
            ),
            (
                "also",
                Fact::Path(PathBuf::from(r"\\CanaryNas\share\x.pdf")),
            ),
        ],
    );
    witness::warn(
        channel::SYNC,
        "a reason with places and people in it",
        &[(
            "why",
            Fact::Why(format!(
                r"i/o at {home}\Canary Notes\a.md and E:\CanaryVault\b.md and /Volumes/CanaryDisk/y for canary@example.com, machine dev_q7x9k2m1"
            )),
        )],
    );
    witness::warn(
        channel::HOOK,
        "a hook of the person's did not run as written",
        &[
            ("hook", Fact::Id("canary-hook-name".into())),
            ("why", Fact::Code("timedOut")),
        ],
    );
    witness::note(
        channel::DOOR,
        said::TURNED_AWAY,
        &[
            ("tool", Fact::Id("canary tool with spaces".into())),
            ("by", Fact::Word("tool")),
        ],
    );
    witness::warn(
        channel::DOOR,
        "a tool was turned away with words of its own",
        &[("tool", Fact::Id("canary tool with spaces".into()))],
    );
    witness::note(
        channel::DOOR,
        said::INTRODUCED,
        &[("as", Fact::Id("canary client with spaces".into()))],
    );
    witness::warn(
        channel::DOOR,
        "a client with words of its own",
        &[("as", Fact::Id("canary client with spaces".into()))],
    );
    witness::error(
        channel::WINDOW,
        "the window broke and stopped drawing",
        &[
            ("kind", Fact::Why("SyntaxError".into())),
            (
                "said",
                Fact::Why(r#"Unexpected token 'x', "canary words" is not valid JSON"#.into()),
            ),
        ],
    );
    witness::fatal(
        channel::WINDOW,
        "panicked",
        &[(
            "at",
            Fact::Id(format!(r"{home}\CanaryProject\src\main.rs:9")),
        )],
    );
    witness::stops();

    let logs = read_logs(&paths);
    assert!(logs.contains("panicked"), "{logs}");

    let hidden = Hidden::default()
        .root(&paths.data().display().to_string(), "<data>")
        .root(&paths.config().display().to_string(), "<config>")
        .root(&home, "~")
        .user(Some(account.clone()));
    let text = composed(&head(), &logs, &jiff::ZonedDateTime::now(), &hidden);
    let lower = text.to_lowercase();
    assert!(!lower.contains(&account.to_lowercase()), "{text}");
    for canary in [
        "canary",
        "secret.pdf",
        "q7x9k2m1",
        "example.com",
        "/volumes/",
        "e:\\",
        "e:/",
        "with spaces",
    ] {
        assert!(!lower.contains(canary), "{canary} in\n{text}");
    }
    assert!(!text.contains(&tmp.path().display().to_string()), "{text}");
    for kept in [
        "<path>",
        "<hook>",
        "<tool>",
        "<client>",
        "<machine>",
        "said=<withheld>",
        "a hook of the person's did not run as written ×1",
        "panics 1",
    ] {
        assert!(text.contains(kept), "{kept} missing in\n{text}");
    }
    assert!(text.starts_with(FORMAT));
    assert!(text.len() <= MOST_BYTES);
}

#[test]
fn a_worst_case_log_still_fits_an_issue_and_keeps_its_summary() {
    let mut logs = String::new();
    for at in 0..12_000 {
        logs.push_str(&line(
            "2026-12-08 10:00:00",
            'w',
            if at % 3 == 0 { "ERROR" } else { "WARN" },
            &format!("c{}", at % 500),
            &format!("{} {at}", "ñandú çedilla ".repeat(8)),
            &format!(
                "why=\"{}\"  more=\"{}\"",
                "漢字é".repeat(120),
                "é".repeat(at % 301)
            ),
        ));
    }
    let began = std::time::Instant::now();
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(
        began.elapsed() < std::time::Duration::from_secs(30),
        "{:?}",
        began.elapsed()
    );
    assert!(text.len() <= MOST_BYTES, "{}", text.len());
    assert!(text.starts_with(FORMAT));
    for subject in all_subjects() {
        assert!(text.contains(subject), "{subject} missing");
    }
    assert!(text.contains("== what went wrong"), "{text}");
    assert!(text.contains("older lines left out"), "{text}");
}

#[test]
fn every_fact_a_witness_writes_is_read_back_and_nothing_counts_as_unread() {
    use crate::witness::{self, Fact, channel};

    let _alone = witness::ALONE.lock().unwrap_or_else(|e| e.into_inner());
    let tmp = tempfile::tempdir().unwrap();
    let paths = crate::paths::Paths::new(tmp.path().join("data"), tmp.path().join("config"));
    witness::opens(&paths, witness::mark::DOOR);
    witness::warn(
        channel::STORE,
        "every kind of fact on one line",
        &[
            ("count", Fact::Count(7)),
            ("bytes", Fact::Bytes(123_456)),
            ("id", Fact::Id("01ABCDEF".into())),
            ("code", Fact::Code("badJson")),
            ("path", Fact::Path(tmp.path().join("store").join("x.tisty"))),
            (
                "why",
                Fact::Why("said \"quoted\" and =equals=  twice".into()),
            ),
            ("word", Fact::Word("windows")),
        ],
    );
    witness::error(channel::STORE, "a line with no facts at all", &[]);
    witness::fatal(
        channel::STORE,
        "panicked",
        &[("at", Fact::Id("a.rs:1".into()))],
    );
    witness::note(channel::SYNC, said::CARRY, &[("moved", Fact::Word("no"))]);
    witness::stops();

    let logs = read_logs(&paths);
    let text = composed(
        &head(),
        &logs,
        &jiff::ZonedDateTime::now(),
        &Hidden::default(),
    );
    assert!(!text.contains("could not be read"), "{text}\n--\n{logs}");
    assert!(text.contains("every kind of fact on one line ×1"), "{text}");
    assert!(text.contains("a line with no facts at all ×1"), "{text}");
    assert!(text.contains("count=7"), "{text}");
    assert!(text.contains("bytes=123456"), "{text}");
    assert!(text.contains("code=badJson"), "{text}");
    assert!(text.contains("word=windows"), "{text}");
    assert!(text.contains("this log file began"), "{text}");
    assert!(text.contains("panics 1"), "{text}");
    assert!(text.contains("1 carries in 24 h"), "{text}");
}

#[test]
fn a_line_in_an_older_format_is_read_or_left_out_never_copied_blind() {
    let old = "2026-08-11 10:00:00-04  WARN   sync      folder unreachable\n";
    let text = composed(&head(), old, &now(), &Hidden::default());
    assert!(
        text.contains("folder unreachable")
            || text.contains("1 lines of the logs could not be read"),
        "{text}"
    );

    let junk = [
        "not a log line, C:\\Users\\Canary\\secret and canary@example.com\n",
        "2026-08-11 10:00:00-04  MAYBE  sync      canary words E:\\CanaryVault\n",
        "\u{0}\u{1}canary binary \u{fffd}\n",
    ]
    .concat();
    let text = composed(&head(), &junk, &now(), &Hidden::default());
    assert!(!text.to_lowercase().contains("canary"), "{text}");
    assert!(
        text.contains("3 lines of the logs could not be read"),
        "{text}"
    );
}

#[test]
fn the_summary_counts_only_what_it_says_it_counts() {
    let mut logs = String::new();
    // Two window starts and one door's start today; one window start two days ago.
    for (at, mark) in [
        ("2026-12-06 09:00:00", 'w'),
        ("2026-12-08 08:00:00", 'w'),
        ("2026-12-08 09:00:00", 'w'),
        ("2026-12-08 09:30:00", 'd'),
    ] {
        logs.push_str(&line(at, mark, "NOTE", "window", said::WINDOW_OPENED, ""));
    }
    for at in [
        "2026-12-07 11:00:00",
        "2026-12-08 07:00:00",
        "2026-12-08 07:30:00",
    ] {
        logs.push_str(&line(at, 'w', "WARN", "window", said::WITHOUT_GOODBYE, ""));
    }
    // One panic older than a day, two within it; the newest is the one shown.
    for (at, who) in [
        ("2026-12-01 10:00:00", "first.rs:1"),
        ("2026-12-08 10:00:00", "second.rs:2"),
        ("2026-12-08 11:00:00", "third.rs:3"),
    ] {
        logs.push_str(&line(
            at,
            'w',
            "FATAL",
            "window",
            said::PANICKED,
            &format!("at={who}"),
        ));
    }
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(text.contains("2 window starts in 24 h"), "{text}");
    assert!(
        text.contains("window ended without goodbye 2"),
        "one of the three is older than a day\n{text}"
    );
    assert!(text.contains("panics 2"), "{text}");
    let panic = text
        .lines()
        .find(|one| one.starts_with("last panic:"))
        .unwrap();
    assert!(panic.contains("third.rs:3"), "{panic}");
    assert!(!panic.contains("second.rs"), "{panic}");
}

#[test]
fn the_last_day_is_counted_from_now_and_not_from_the_last_line() {
    let logs = [
        line(
            "2026-12-05 10:00:00",
            'w',
            "NOTE",
            "window",
            said::WINDOW_OPENED,
            "",
        ),
        line(
            "2026-12-05 11:00:00",
            'w',
            "NOTE",
            "window",
            said::WINDOW_OPENED,
            "",
        ),
        line(
            "2026-12-05 11:30:00",
            'w',
            "FATAL",
            "window",
            said::PANICKED,
            "at=a.rs:1",
        ),
    ]
    .concat();
    let later = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(later.contains("0 window starts in 24 h"), "{later}");
    assert!(later.contains("panics 0"), "{later}");
    assert!(
        later.contains("a.rs:1"),
        "the panic is still the last one\n{later}"
    );

    let then: Zoned = "2026-12-05T12:00:00-03:00[America/Santiago]"
        .parse()
        .unwrap();
    let same_day = composed(&head(), &logs, &then, &Hidden::default());
    assert!(same_day.contains("2 window starts in 24 h"), "{same_day}");
    assert!(same_day.contains("panics 1"), "{same_day}");
}

#[test]
fn a_folder_with_spaces_is_hidden_whole_even_inside_a_reason() {
    let logs = line(
        "2026-12-08 10:00:00",
        'w',
        "WARN",
        "store",
        "could not open",
        r#"why="could not open D:\Clients\Acme Merger Plan and more""#,
    );
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(!text.contains("Merger"), "{text}");
    assert!(!text.contains("Acme"), "{text}");
}

#[test]
fn an_account_named_like_a_word_of_the_report_leaves_the_report_alone() {
    let hidden = Hidden::default()
        .root(r"C:\Users\data", "~")
        .user(Some("data".into()));
    let logs = line(
        "2026-12-08 10:00:00",
        'w',
        "WARN",
        "store",
        "the data could not be read",
        r#"at="D:\shared\data\x""#,
    );
    let text = composed(&head(), &logs, &now(), &hidden);
    assert!(text.contains("\ndata: usual folder"), "{text}");
    assert!(text.contains("the data could not be read"), "{text}");
}

#[test]
fn only_tisty_s_own_places_under_the_home_keep_their_path() {
    let hidden = Hidden::default()
        .root(r"C:\Users\Canary", "~")
        .user(Some("Canary".into()));
    let logs = [
        line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "attach",
            "unread",
            r#"at="C:\Users\Canary\AppData\Local\Temp\Acme Due Diligence\x.pdf""#,
        ),
        line(
            "2026-12-08 10:00:01",
            'w',
            "WARN",
            "store",
            "skipped",
            r#"at="C:\Users\Canary\.tisty\data\store\active.tisty""#,
        ),
    ]
    .concat();
    let text = composed(&head(), &logs, &now(), &hidden);
    assert!(!text.contains("Acme"), "{text}");
    assert!(text.contains(r"~\.tisty\data\store\active.tisty"), "{text}");
}

fn bare(text: String) -> String {
    text.trim_end().to_string()
}

fn broke(said: &str) -> String {
    bare(line(
        "2026-12-08 10:00:02",
        'w',
        "ERROR",
        "window",
        "the window broke and stopped drawing",
        &format!(r#"kind="SyntaxError"  said="{said}"  frames="a.js:1""#),
    ))
}

#[test]
fn an_old_window_break_that_kept_the_persons_words_is_scrubbed_and_nothing_else_changes() {
    let old = broke("Unexpected token in CANARY task title");
    let new = scrubbed(&old).expect("rewritten");

    assert_eq!(
        new,
        bare(line(
            "2026-12-08 10:00:02",
            'w',
            "ERROR",
            "window",
            "the window broke and stopped drawing",
            r#"kind="SyntaxError"  said=<withheld>  frames="a.js:1""#,
        ))
    );
    assert!(!new.contains("CANARY"), "{new}");
}

#[test]
fn a_line_the_report_would_keep_is_left_as_it_is() {
    assert_eq!(scrubbed(&broke("railed is not defined")), None);
    assert_eq!(
        scrubbed(&bare(line(
            "2026-12-08 10:00:02",
            'w',
            "NOTE",
            "window",
            said::WINDOW_OPENED,
            ""
        ))),
        None
    );
}

#[test]
fn the_toolkit_s_reasons_are_withheld_unless_a_listened_library_said_them() {
    let toolkit = |from: &str| {
        bare(line(
            "2026-12-08 10:00:02",
            'w',
            "WARN",
            "window",
            said::TOOLKIT_COMPLAINED,
            &format!(r#"from="{from}"  why="CANARY""#),
        ))
    };

    let new = scrubbed(&toolkit("html5ever::tree")).expect("rewritten");
    assert!(new.contains("why=<withheld>"), "{new}");
    assert!(new.contains(r#"from="html5ever::tree""#), "{new}");
    assert!(!new.contains("CANARY"), "{new}");

    assert_eq!(scrubbed(&toolkit("tao::window")), None);
}

#[test]
fn the_name_of_an_old_hook_is_scrubbed() {
    let old = bare(line(
        "2026-12-08 10:00:02",
        'w',
        "WARN",
        "hook",
        "a hook timed out",
        "hook=secret-hook  seconds=20",
    ));
    let new = scrubbed(&old).expect("rewritten");
    assert!(new.contains("hook=<hook>"), "{new}");
    assert!(new.contains("seconds=20"), "{new}");
    assert!(!new.contains("secret-hook"), "{new}");
}

#[test]
fn a_quoted_reason_with_two_spaces_inside_is_one_fact() {
    let (said, facts, _) = said_and_facts(r#"it failed  why="one  two  three"  seconds=4"#);
    assert_eq!(said, "it failed");
    assert_eq!(
        facts,
        vec![
            ("why".to_string(), r#""one  two  three""#.to_string()),
            ("seconds".to_string(), "4".to_string()),
        ]
    );

    let (_, facts, _) = said_and_facts(r#"it failed  why="a \"quoted\"  word"  seconds=4"#);
    assert_eq!(facts.len(), 2, "{facts:?}");
    assert_eq!(facts[1].0, "seconds");
}

#[test]
fn what_is_not_a_line_of_the_log_is_not_scrubbed() {
    assert_eq!(scrubbed(""), None);
    assert_eq!(scrubbed("just some text  hook=name"), None);
    assert_eq!(
        scrubbed("not a time  - 1  ERROR  window  broke  said=\"x\""),
        None
    );
    assert_eq!(scrubbed("--- a heading of the file ---"), None);
}

fn kept_logs(
    room: &std::path::Path,
) -> (crate::paths::Paths, std::path::PathBuf, std::path::PathBuf) {
    let paths = crate::paths::Paths::new(room.join("data"), room.join("config"));
    let live = crate::witness::file(&paths);
    std::fs::create_dir_all(live.parent().unwrap()).unwrap();
    let old = live.with_extension("log.1");
    (paths, live, old)
}

#[test]
fn the_logs_on_disk_are_rewritten_where_a_line_is_bad_and_left_alone_otherwise() {
    let room = tempfile::tempdir().unwrap();
    let (paths, live, old) = kept_logs(room.path());
    let good = line(
        "2026-12-08 10:00:00",
        'w',
        "NOTE",
        "window",
        said::WINDOW_OPENED,
        "",
    );
    let bad = broke("CANARY words") + "\n";
    let clean = good.repeat(3);
    std::fs::write(&live, format!("{good}{bad}{good}")).unwrap();
    std::fs::write(&old, format!("{bad}{good}")).unwrap();
    let before = std::fs::read(&live).unwrap();
    assert!(before.windows(6).any(|w| w == b"CANARY"));

    scrub_logs(&paths);

    let live_now = std::fs::read_to_string(&live).unwrap();
    let old_now = std::fs::read_to_string(&old).unwrap();
    assert!(!live_now.contains("CANARY") && !old_now.contains("CANARY"));
    assert!(live_now.contains("said=<withheld>"), "{live_now}");
    let lines: Vec<&str> = live_now.split_inclusive('\n').collect();
    assert_eq!(lines.len(), 3);
    assert_eq!(lines[0], good);
    assert_eq!(lines[2], good);
    assert!(old_now.ends_with(&good), "{old_now}");
    assert!(!crate::witness::scrubbing(&live).exists());
    assert!(!crate::witness::scrubbing(&old).exists());

    // Nothing left to scrub: the next pass leaves the bytes as they are.
    std::fs::write(&live, &clean).unwrap();
    let before = std::fs::read(&live).unwrap();
    scrub_logs(&paths);
    assert_eq!(std::fs::read(&live).unwrap(), before);
    assert!(!crate::witness::scrubbing(&live).exists());
}

#[test]
fn a_panic_shows_its_forty_eight_frames_in_the_report() {
    let frames: Vec<String> = (1..=48).map(|one| format!("+0x{:x}", one * 16)).collect();
    let logs = line(
        "2026-12-08 10:00:00",
        'w',
        "FATAL",
        "window",
        said::PANICKED,
        &format!(
            r#"at=a.rs:1:2  thread=main  message="boom"  frames={}"#,
            frames.join(" ")
        ),
    );
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    let last = text
        .lines()
        .find(|one| one.starts_with("last panic:"))
        .expect("last panic");
    assert!(last.contains("+0x300"), "{last}");
}

#[test]
fn library_errors_and_warnings_are_counted_in_the_last_day_only() {
    let said = |when: &str, gravity: &str, said: &str| line(when, 'w', gravity, "window", said, "");
    let logs = [
        said(
            "2026-12-08 10:00:00",
            "ERROR",
            "a library failed, tauri::manager: one",
        ),
        said(
            "2026-12-08 10:00:01",
            "WARN",
            "a library warned, tao::window: two",
        ),
        said(
            "2026-12-08 10:00:02",
            "WARN",
            "a library warned, tao::window: three",
        ),
        said(
            "2026-12-01 10:00:00",
            "ERROR",
            "a library failed, tauri::manager: old",
        ),
        said(
            "2026-12-01 10:00:01",
            "WARN",
            "a library warned, tao::window: old",
        ),
    ]
    .concat();
    let text = composed(&head(), &logs, &now(), &Hidden::default());
    assert!(
        text.contains("library errors 1 · library warnings 2"),
        "{text}"
    );
}

#[test]
fn the_tools_and_clients_a_door_still_names_stay_on_disk() {
    for facts in ["tool=Bash  ms=40", "as=\"Claude Code\"  version=2"] {
        let kept = bare(line(
            "2026-12-08 10:00:02",
            'd',
            "NOTE",
            "door",
            "a client introduced itself",
            facts,
        ));
        assert_eq!(scrubbed(&kept), None, "{kept}");
    }
}

#[test]
fn a_line_read_only_in_part_is_left_as_it_was() {
    let odd = bare(line(
        "2026-12-08 10:00:02",
        'w',
        "WARN",
        "window",
        "the window met an error and kept drawing",
        "said=\"leaked words\"  and a tail without a name",
    ));
    assert_eq!(scrubbed(&odd), None, "{odd}");
}

#[test]
fn a_said_already_withheld_is_left_alone() {
    let kept = bare(line(
        "2026-12-08 10:00:02",
        'w',
        "WARN",
        "window",
        "the window met an error and kept drawing",
        "kind=\"TypeError\"  said=\"<withheld>\"  frames=\"at x\"",
    ));
    assert_eq!(scrubbed(&kept), None, "{kept}");
}

#[test]
fn a_folder_with_a_bracket_a_comma_or_an_apostrophe_is_hidden_whole() {
    for (folder, name) in [
        (r"D:\Clients (2026)\Acme Merger\plan.md", "Acme"),
        (r"D:\Clients\Acme, Inc\plan.md", "Inc"),
        (r"D:\Clients\O'Brien Estate\plan.md", "Brien"),
        (
            r"C:\Users\someone\Clients (2026)\Acme Merger\plan.md",
            "Acme",
        ),
    ] {
        let logs = line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "store",
            "could not open",
            &format!(r#"why="could not open {folder}""#),
        );
        let hidden = Hidden::default().root(r"C:\Users\someone", "~");
        let text = composed(&head(), &logs, &now(), &hidden);
        assert!(!text.contains(name), "{folder}: {text}");
    }
}

#[test]
fn a_root_hides_only_itself_and_never_the_start_of_a_sibling_folder() {
    let hidden = Hidden::default()
        .root(r"C:\Users\Admin", "~")
        .root(r"D:\Tisty", "<folder>");
    for at in [
        r"C:\Users\Administrator\Acme Merger\x.pdf",
        r"D:\Tisty Backup\Acme Merger\x.pdf",
    ] {
        let logs = line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "store",
            "could not open",
            &format!(r#"at="{at}""#),
        );
        let text = composed(&head(), &logs, &now(), &hidden);
        assert!(!text.contains("Acme"), "{at}: {text}");
    }
}

#[test]
fn a_unix_home_and_a_shared_folder_stay_hidden_wherever_they_end() {
    let hidden = Hidden::default()
        .root("/Users/ana", "~")
        .root(r"\nas\share\Tisty", "<folder>")
        .user(Some("ana".into()));
    for (fact, name) in [
        (r#"why="seen [/Users/ana/Acme Merger/x]""#, "Acme"),
        (
            r#"why="denied:/Users/ana/Acme Merger is not a folder""#,
            "Acme",
        ),
        (
            r#"why="denied:/Users/ana.old/Acme Merger is not a folder""#,
            "Acme",
        ),
        (
            r#"why="could not reach :\nas\share\Tisty Backup\Acme Merger""#,
            "Acme",
        ),
        (r#"why="seen [/Users/ana]""#, "ana"),
    ] {
        let logs = line(
            "2026-12-08 10:00:00",
            'w',
            "WARN",
            "store",
            "could not open",
            fact,
        );
        let text = composed(&head(), &logs, &now(), &hidden);
        assert!(!text.contains(name), "{fact}: {text}");
    }
}

fn door_line(facts: &str) -> String {
    bare(line(
        "2026-12-08 10:00:02",
        'd',
        "NOTE",
        "door",
        "the door was asked for a method it does not know",
        facts,
    ))
}

#[test]
fn a_method_an_older_door_wrote_from_a_client_s_own_words_is_scrubbed_to_other() {
    let old = door_line("method=acme-tool/for-Rina");
    let new = scrubbed(&old).expect("rewritten");
    assert!(new.ends_with("method=other"), "{new}");
    assert!(!new.contains("Rina"), "{new}");
}

#[test]
fn a_method_the_protocol_defines_and_the_word_other_stay_as_written() {
    for method in ["tasks/get", "prompts/get", "resources/read", "other"] {
        let kept = door_line(&format!("method={method}"));
        assert_eq!(scrubbed(&kept), None, "{kept}");
    }
}

fn hook_line(facts: &str) -> String {
    bare(line(
        "2026-12-08 10:00:02",
        'h',
        "WARN",
        "hook",
        "a hook of the person's did not run as written",
        facts,
    ))
}

#[test]
fn the_error_of_a_hook_written_by_its_name_is_withheld_in_both_old_forms() {
    let old = hook_line(
        r#"hook=rina-secret  agent=claude  why=failed  error="rina-secret exited with 2: Rina's folder""#,
    );
    let new = scrubbed(&old).expect("rewritten");
    assert!(new.contains("hook=<hook>"), "{new}");
    assert!(new.contains("error=<withheld>"), "{new}");
    assert!(!new.contains("Rina"), "{new}");

    let once = hook_line(r#"hook=<hook>  agent=claude  why=failed  error="rina-secret exited""#);
    let new = scrubbed(&once).expect("rewritten");
    assert!(new.contains("error=<withheld>"), "{new}");
    assert!(!new.contains("rina-secret"), "{new}");
}

#[test]
fn every_line_the_current_code_writes_for_a_hook_and_a_method_is_left_as_it_is() {
    let kept = [
        hook_line(
            r#"hook_print=ab12cd34  agent=claude  why=failed  ms=40  error="exited with 2: the script""#,
        ),
        hook_line("hook_print=ab12cd34  agent=claude  why=timed_out  ms=20000  tool=Bash"),
        hook_line(
            r#"hook_print=ab12cd34  agent=claude  why=failed  ms=9  tool=Bash  distro=Ubuntu  error="x""#,
        ),
        door_line("method=other"),
        door_line("method=tasks/get"),
    ];
    for line in kept {
        assert_eq!(scrubbed(&line), None, "{line}");
    }
}
