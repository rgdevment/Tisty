use super::*;
use serde_json::json;
use tisty_plugin::manifest::Reach;
use tisty_plugin::record::Grant;
use tisty_plugin::trust::Provenance;

const SECRET: &str = "echo ghp_1234567890abcdefghijklmnopqrstuvwx\n";

// Each test names its own plugin: the waiting scripts are shared.
fn plugin(id: &str) -> Installed {
    let granted = vec![Grant {
        id: Method::ProcessesRun.permission().to_owned(),
        required: false,
        reach: Reach::Everything,
        within: None,
    }];
    Installed {
        id: id.to_owned(),
        name: id.to_owned(),
        version: "1.0.0".to_owned(),
        api: "1.0.0".to_owned(),
        print: "abc".to_owned(),
        provenance: Provenance::Reviewed,
        declared: granted.clone(),
        granted,
        guides: BTreeMap::new(),
        linked: Vec::new(),
        sealed_by: None,
        stated: tisty_plugin::runs::Stated::default(),
    }
}

fn script(name: &str, script: &str) -> Value {
    json!({"name": name, "script": script})
}

fn unseen() -> &'static Runs {
    static RUNS: std::sync::OnceLock<Runs> = std::sync::OnceLock::new();
    RUNS.get_or_init(Runs::default)
}

fn run(
    who: &Installed,
    ticket: &str,
    scratch: &Path,
    stopped: &dyn Fn() -> bool,
) -> Result<Ran, Refused> {
    let shown = Shown {
        runs: unseen(),
        tell: &|_| (),
    };
    super::run(who, ticket, scratch, shown, stopped)
}

// What this computer can run, as the neighbours' hook tests do: PowerShell and a POSIX shell, wherever found.
fn shells<'a>(posix: &'a str, windows: &'a str) -> Vec<(&'static str, &'a str)> {
    let mut all = Vec::new();
    if interpreter("t.sh").is_ok() {
        all.push(("t.sh", posix));
    }
    if interpreter("t.ps1").is_ok() {
        all.push(("t.ps1", windows));
    }
    all
}

// Without this, a lookup asked the wrong way would skip every run and still pass.
#[test]
fn this_computer_runs_at_least_one_kind_of_script() {
    assert!(ending().is_some());
}

fn ending() -> Option<&'static str> {
    shells("", "").first().map(|(name, _)| &name[2..])
}

fn go(
    who: &Installed,
    name: &str,
    body: &str,
    seconds: u64,
    scratch: &Path,
    stopped: &dyn Fn() -> bool,
) -> Result<Ran, Refused> {
    let args = json!({"name": name, "script": body, "timeoutMs": seconds * 1_000});
    let looked = look(who, asked(&args).map_err(|fault| fault.why)?)?;
    run(who, &looked.ticket, scratch, stopped)
}

fn quick(who: &Installed, name: &str, body: &str, scratch: &Path) -> Result<Ran, Refused> {
    go(who, name, body, 60, scratch, &|| false)
}

fn left_in(scratch: &Path) -> usize {
    std::fs::read_dir(scratch).unwrap().count()
}

#[test]
fn a_script_with_a_name_comes_with_seconds_that_default_to_sixty() {
    let asked_ok = asked(&script("a.sh", "echo hi\n"));

    assert_eq!(
        asked_ok,
        Ok(Asked {
            name: "a.sh".to_owned(),
            script: "echo hi\n".to_owned(),
            seconds: 60,
        })
    );
    for (within, seconds) in [(1_000, 1), (1_001, 2), (600_000, 600)] {
        let args = json!({"name": "a.py", "script": "x", "timeoutMs": within});
        assert_eq!(asked(&args).unwrap().seconds, seconds);
    }
}

#[test]
fn a_call_missing_something_or_with_the_wrong_types_names_it() {
    for (args, field) in [
        (json!({}), "name"),
        (json!({"name": "a.sh"}), "script"),
        (json!({"script": "x"}), "name"),
        (json!({"name": 3, "script": "x"}), "name"),
        (json!({"name": "a.sh", "script": 3}), "script"),
        (json!({"name": ["a.sh"], "script": "x"}), "name"),
        (
            json!({"name": "a.sh", "script": "x", "seconds": 5}),
            "seconds",
        ),
        (
            json!({"name": "a.sh", "script": "x", "timeoutMs": null}),
            "timeoutMs",
        ),
        (
            json!({"name": "a.sh", "script": "x", "timeoutMs": "5"}),
            "timeoutMs",
        ),
        (
            json!({"name": "a.sh", "script": "x", "timeoutMs": 1000.5}),
            "timeoutMs",
        ),
        (
            json!({"name": "a.sh", "script": "x", "timeoutMs": -1}),
            "timeoutMs",
        ),
        (
            json!({"name": "a.sh", "script": "x", "timeoutMs": true}),
            "timeoutMs",
        ),
    ] {
        assert_eq!(asked(&args), Err(Fault::invalid(field)), "{args}");
    }
}

#[test]
fn a_name_is_a_plain_lowercase_file_with_an_ending_that_can_be_run() {
    for name in [
        "", "a/b.sh", "a\\b.sh", "../a.sh", "..\\a.sh", "..", "C:a.sh", "A.sh", "a.SH", "a", "a.",
        ".sh", "-a.sh", "a.exe", "a.txt", "a b.sh",
    ] {
        assert_eq!(
            asked(&script(name, "x")),
            Err(Fault::invalid("name")),
            "{name:?}"
        );
    }
    for name in ["a.sh", "a.ps1", "a.py", "a.js", "a-b_1.v2.sh"] {
        assert!(asked(&script(name, "x")).is_ok(), "{name}");
    }
}

#[test]
fn a_blank_script_is_invalid() {
    for body in ["", "   ", "\n\t \r\n"] {
        assert_eq!(
            asked(&script("a.sh", body)),
            Err(Fault::invalid("script")),
            "{body:?}"
        );
    }
}

#[test]
fn a_time_outside_one_second_to_ten_minutes_is_invalid() {
    for within in [0, 999, 600_001] {
        let args = json!({"name": "a.sh", "script": "x", "timeoutMs": within});
        assert_eq!(asked(&args), Err(Fault::invalid("timeoutMs")), "{within}");
    }
}

#[test]
fn a_script_over_the_most_a_person_can_read_is_too_big() {
    let most = "x".repeat(SCRIPT_AT_MOST);
    assert!(asked(&script("a.sh", &most)).is_ok());

    let over = "x".repeat(SCRIPT_AT_MOST + 1);
    assert_eq!(asked(&script("a.sh", &over)), Err(Refused::TooBig.into()));
}

#[test]
fn a_device_name_of_windows_is_invalid_but_one_that_only_starts_like_it_is_fine() {
    for name in ["nul.py", "com1.sh", "con.js"] {
        assert_eq!(
            asked(&script(name, "x")),
            Err(Fault::invalid("name")),
            "{name}"
        );
    }
    assert!(asked(&script("console.py", "x")).is_ok());
}

#[test]
fn a_line_end_the_dialog_does_not_show_is_unfit_and_the_usual_ones_are_not() {
    for body in [
        "a\rb\n",
        "a\r",
        "a\r\r\nb",
        "a\u{b}b",
        "a\u{c}b",
        "a\u{85}b",
        "a\u{2028}b",
        "a\u{2029}b",
    ] {
        assert_eq!(
            asked(&script("a.sh", body)),
            Err(Refused::Unfit.into()),
            "{body:?}"
        );
    }
    for body in ["a\nb\n", "a\tb\n", "caf\u{e9} \u{f1}\n"] {
        assert!(asked(&script("a.sh", body)).is_ok(), "{body:?}");
    }
    let windows = "a\r\nb\r\n";
    assert_eq!(asked(&script("a.sh", windows)), Err(Refused::Unfit.into()));
    for name in ["a.ps1", "a.py", "a.js"] {
        assert!(asked(&script(name, windows)).is_ok(), "{name}");
    }
}

#[test]
fn without_the_permission_to_run_it_is_denied() {
    let mut who = plugin("p-run-no-permission");
    who.granted.clear();
    let state = tisty_core::State::default();
    let args = script("a.sh", "exit 0\n");

    let planned = crate::plugin_bridge::plan(&state, &who, Method::ProcessesRun, &args);
    assert_eq!(
        planned.err(),
        Some(lacking("processes.run", tisty_plugin::calls::Ask::Settings))
    );
    assert_eq!(
        run(&who, "any", Path::new("nowhere"), &|| false),
        Err(lacking("processes.run", tisty_plugin::calls::Ask::Settings))
    );
}

#[test]
fn a_script_with_a_secret_is_unfit_before_it_is_ever_shown() {
    assert_eq!(
        asked(&script("a.sh", SECRET)),
        Err(Refused::For(tisty_plugin::calls::Cause::Secret).into())
    );
}

#[test]
fn the_look_gives_the_name_the_program_the_lines_and_the_seconds() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-look");
    let name = format!("a.{end}");
    let args = json!({"name": name, "script": "one\ntwo\nthree\n", "timeoutMs": 7_000});

    let looked = look(&who, asked(&args).unwrap()).unwrap();

    assert_eq!(looked.name, name);
    assert_eq!(looked.script, "one\ntwo\nthree\n");
    assert_eq!(looked.lines, 3);
    assert_eq!(looked.seconds, 7);
    assert!(!looked.with.is_empty());
    assert!(!looked.ticket.is_empty());
}

#[test]
fn hidden_characters_come_out_spelled_in_the_look() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-hidden");
    let body = "echo he\u{200b}llo \u{202e}dlrow\n";

    let looked = look(&who, asked(&script(&format!("a.{end}"), body)).unwrap()).unwrap();

    assert!(
        looked.script.contains("he⟨U+200B⟩llo ⟨U+202E⟩dlrow"),
        "{}",
        looked.script
    );
    assert!(!looked.script.contains(['\u{200b}', '\u{202e}']));
}

#[test]
fn what_runs_is_the_true_text_and_not_the_one_spelled_for_the_person() {
    if interpreter("t.sh").is_err() {
        return;
    }
    let who = plugin("p-run-true-text");
    let scratch = tempfile::tempdir().unwrap();

    let ran = quick(&who, "t.sh", "echo 'a\u{200b}b' >&2\n", scratch.path()).unwrap();

    assert_eq!(ran.error.text, "a\u{200b}b");
}

#[test]
fn the_same_script_has_the_same_print_and_another_script_or_name_another() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-print");
    let print = |name: &str, body: &str| {
        let args = asked(&script(&format!("{name}.{end}"), body)).unwrap();
        look(&who, args).unwrap().print
    };

    let first = print("a", "one\n");

    assert_eq!(first, print("a", "one\n"));
    assert_ne!(first, print("a", "two\n"));
    assert_ne!(first, print("b", "one\n"));
    assert_ne!(print("a", "one\n"), print("a", "one\n\n"));
}

#[test]
fn the_tickets_of_the_same_script_differ_though_its_print_does_not() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-tickets");
    let args = script(&format!("a.{end}"), "one\n");

    let first = look(&who, asked(&args).unwrap()).unwrap();
    let again = look(&who, asked(&args).unwrap()).unwrap();

    assert_ne!(first.ticket, again.ticket);
    assert_eq!(first.print, again.print);
}

#[test]
fn what_the_window_is_told_has_exactly_these_fields() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-json");
    let looked = look(&who, asked(&script(&format!("a.{end}"), "one\n")).unwrap()).unwrap();

    let told = serde_json::to_value(&looked).unwrap();
    let mut keys: Vec<&str> = told
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();

    assert_eq!(
        keys,
        [
            "lines", "name", "print", "script", "seconds", "ticket", "with"
        ]
    );
    let ran = Ran {
        code: Some(0),
        error: Body {
            text: String::new(),
            cut: false,
        },
        timed_out: false,
        took_ms: 1,
    };
    assert_eq!(
        serde_json::to_value(ran).unwrap(),
        json!({"code": 0, "error": {"text": "", "cut": false}, "timedOut": false, "tookMs": 1})
    );
}

#[test]
fn a_ticket_nobody_gave_is_missing() {
    let who = plugin("p-run-unknown-ticket");

    assert_eq!(
        run(
            &who,
            "01ARZ3NDEKTSV4RRFFQ69G5FAV",
            Path::new("nowhere"),
            &|| false
        ),
        Err(Refused::Missing)
    );
}

#[test]
fn a_ticket_works_once() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-twice");
    let scratch = tempfile::tempdir().unwrap();
    let args = script(&format!("a.{end}"), "exit 0\n");
    let waiting = look(&who, asked(&args).unwrap()).unwrap().ticket;

    assert!(run(&who, &waiting, scratch.path(), &|| false).is_ok());

    assert_eq!(
        run(&who, &waiting, scratch.path(), &|| false),
        Err(Refused::Missing)
    );
}

#[test]
fn the_ticket_of_another_plugin_is_missing_and_does_not_undo_the_one_waiting() {
    let Some(end) = ending() else { return };
    let mine = plugin("p-run-mine");
    let other = plugin("p-run-other");
    let scratch = tempfile::tempdir().unwrap();
    let args = script(&format!("a.{end}"), "exit 0\n");
    let waiting = look(&mine, asked(&args).unwrap()).unwrap().ticket;

    assert_eq!(
        run(&other, &waiting, scratch.path(), &|| false),
        Err(Refused::Missing)
    );

    assert!(run(&mine, &waiting, scratch.path(), &|| false).is_ok());
}

#[test]
fn a_newer_script_replaces_the_older_and_a_yes_to_the_older_leaves_none_waiting() {
    let Some(end) = ending() else { return };
    let who = plugin("p-run-newer");
    let scratch = tempfile::tempdir().unwrap();
    let args = script(&format!("a.{end}"), "exit 0\n");
    let wait = || look(&who, asked(&args).unwrap()).unwrap().ticket;
    let yes = |ticket: &str| run(&who, ticket, scratch.path(), &|| false);

    let older = wait();
    let newer = wait();
    assert_ne!(older, newer);
    assert_eq!(yes(&older), Err(Refused::Missing));
    assert_eq!(yes(&newer), Err(Refused::Missing));

    wait();
    assert!(yes(&wait()).is_ok());
}

#[test]
fn the_exit_code_and_what_went_to_stderr_come_back() {
    for (name, body) in shells(
        "echo oops >&2; exit 3",
        "[Console]::Error.WriteLine('oops'); exit 3",
    ) {
        let who = plugin(&format!("p-run-code-{name}"));
        let scratch = tempfile::tempdir().unwrap();

        let ran = quick(&who, name, body, scratch.path()).unwrap();

        assert_eq!(ran.code, Some(3), "{name}");
        assert_eq!(ran.error.text, "oops", "{name}");
        assert!(!ran.timed_out, "{name}");
    }
}

#[test]
fn a_secret_a_script_writes_never_reaches_the_plugin() {
    for (name, body) in shells(
        "k=ghp_12345678; echo \"${k}90abcdefghijklmnopqrstuvwx\" >&2",
        "$k = 'ghp_12345678'; [Console]::Error.WriteLine($k + '90abcdefghijklmnopqrstuvwx')",
    ) {
        let who = plugin(&format!("p-run-secret-{name}"));
        let scratch = tempfile::tempdir().unwrap();

        let ran = quick(&who, name, body, scratch.path()).unwrap();

        assert_eq!(ran.code, Some(0), "{name}");
        assert_eq!(ran.error.text, "", "{name}");
    }
}

#[test]
fn it_starts_in_an_empty_folder_holding_only_itself_and_leaves_nothing_behind() {
    for (name, body) in shells(
        "ls -A >&2",
        "[Console]::Error.Write(((Get-ChildItem -Force -Name) -join ','))",
    ) {
        let who = plugin(&format!("p-run-room-{name}"));
        let scratch = tempfile::tempdir().unwrap();

        let ran = quick(&who, name, body, scratch.path()).unwrap();

        assert_eq!(ran.error.text, name);
        assert_eq!(left_in(scratch.path()), 0, "{name}");
    }
}

#[test]
fn it_gets_no_input_so_reading_ends_at_once() {
    for (name, body) in shells(
        "x=$(cat); echo \"eof[$x]\" >&2",
        "$x = [Console]::In.ReadToEnd(); [Console]::Error.Write(\"eof[$x]\")",
    ) {
        let who = plugin(&format!("p-run-stdin-{name}"));
        let scratch = tempfile::tempdir().unwrap();

        let ran = quick(&who, name, body, scratch.path()).unwrap();

        assert_eq!(ran.error.text, "eof[]", "{name}");
        assert_eq!(ran.code, Some(0), "{name}");
    }
}

#[test]
fn it_is_told_which_plugin_runs_it() {
    for (name, body) in shells(
        "echo \"$TISTY_PLUGIN\" >&2",
        "[Console]::Error.Write($env:TISTY_PLUGIN)",
    ) {
        let id = format!("p-run-env-{name}");
        let who = plugin(&id);
        let scratch = tempfile::tempdir().unwrap();

        let ran = quick(&who, name, body, scratch.path()).unwrap();

        assert_eq!(ran.error.text, id);
    }
}

#[test]
fn a_script_past_its_seconds_is_cut_and_says_so() {
    for (name, body) in shells("sleep 30", "Start-Sleep -Seconds 30") {
        let who = plugin(&format!("p-run-timeout-{name}"));
        let scratch = tempfile::tempdir().unwrap();

        let ran = go(&who, name, body, 1, scratch.path(), &|| false).unwrap();

        assert!(ran.timed_out, "{name}");
        assert_eq!(ran.code, None, "{name}");
        assert!(ran.took_ms < 15_000, "{name} {}", ran.took_ms);
        assert_eq!(left_in(scratch.path()), 0, "{name}");
    }
}

#[test]
fn a_stop_gives_cancelled_and_ends_the_script_soon() {
    for (name, body) in shells("sleep 30", "Start-Sleep -Seconds 30") {
        let who = plugin(&format!("p-run-stop-{name}"));
        let scratch = tempfile::tempdir().unwrap();
        let began = Instant::now();
        let stopped = || began.elapsed() > Duration::from_millis(500);

        let ran = go(&who, name, body, 600, scratch.path(), &stopped);

        assert_eq!(ran, Err(Refused::Cancelled), "{name}");
        assert!(began.elapsed() < Duration::from_secs(15), "{name}");
        assert_eq!(left_in(scratch.path()), 0, "{name}");
    }
}

#[test]
fn taking_the_permission_back_ends_the_script_it_let_run() {
    for (name, body) in shells("sleep 30\n", "Start-Sleep -Seconds 30\n") {
        let who = plugin(&format!("p-run-back-{name}"));
        let approved = Approved::default();
        assert!(approved.open(who.clone()));
        let scratch = tempfile::tempdir().unwrap();
        let began = Instant::now();
        let stopped = || {
            if began.elapsed() > Duration::from_millis(500) {
                let mut off = who.clone();
                off.granted.clear();
                approved.renew(off);
            }
            !approved.stands(&who, Method::ProcessesRun)
        };

        let ran = go(&who, name, body, 600, scratch.path(), &stopped);

        assert_eq!(ran, Err(Refused::Cancelled), "{name}");
        assert!(began.elapsed() < Duration::from_secs(15), "{name}");
    }
}

#[test]
fn swept_takes_away_every_folder_no_run_of_this_tisty_holds() {
    let scratch = tempfile::tempdir().unwrap();
    let left = scratch.path().join("left");
    let running = scratch.path().join("running");
    std::fs::create_dir_all(left.join("inside")).unwrap();
    std::fs::create_dir_all(&running).unwrap();
    live().insert(running.clone());

    swept(scratch.path());

    assert!(!left.exists());
    assert!(running.exists());
    live().remove(&running);
    swept(scratch.path());
    assert!(!running.exists());
}

#[test]
fn a_run_leaves_nothing_it_held_marked_as_live() {
    let Some(ending) = ending() else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    quick(
        &plugin("pr-live"),
        &format!("t.{ending}"),
        "exit 0\n",
        scratch.path(),
    )
    .unwrap();

    assert!(!live().iter().any(|one| one.starts_with(scratch.path())));
}

#[test]
fn what_a_dash_or_an_accent_says_is_what_runs() {
    let who = plugin("pr-accents");
    let scratch = tempfile::tempdir().unwrap();
    let posix = "m='done — ; exit 9 #'; [ ${#m} -gt 5 ] || exit 8; exit 3\n";
    // In a Windows code page the dash would end in a quote, and what follows would run.
    let windows = "$m = \"done — ; exit 9 #\"\nif ($m.Length -ne 17) { exit 8 }\nexit 3\n";
    for (name, body) in shells(posix, windows) {
        let ran = quick(&who, name, body, scratch.path()).unwrap();
        assert_eq!(ran.code, Some(3), "{name}: {}", ran.error.text);
    }
}

#[test]
fn python_is_always_marked_powershell_only_with_more_than_ascii_and_the_rest_never() {
    let spelled_as = |name: &str, body: &str| spelled(&asked(&script(name, body)).unwrap());

    for (name, body, marked) in [
        ("a.ps1", "é", true),
        ("a.ps1", "e", false),
        ("a.py", "é", true),
        ("a.py", "e", true),
        ("a.sh", "é", false),
        ("a.js", "é", false),
    ] {
        let want = if marked {
            format!("\u{feff}{body}")
        } else {
            body.to_owned()
        };
        assert_eq!(spelled_as(name, body), want.as_bytes(), "{name} {body}");
    }
    for name in ["a.ps1", "a.py"] {
        assert_eq!(
            spelled_as(name, "\u{feff}é"),
            "\u{feff}é".as_bytes(),
            "{name}"
        );
    }
}

#[test]
fn python_reads_the_text_the_person_was_shown_and_not_a_codec_a_comment_names() {
    if interpreter("t.py").is_err() {
        return;
    }
    let who = plugin("p-run-python");
    let scratch = tempfile::tempdir().unwrap();
    let run_py = |body: &str| quick(&who, "t.py", body, scratch.path()).unwrap();

    // Read as UTF-7 the comment would hold a line that exits with 7.
    let sneaky = "# coding: utf_7\nx = 1  # note +AAo-raise SystemExit(7)\n";
    assert_ne!(run_py(sneaky).code, Some(7));

    assert_eq!(
        run_py("x = 'caf\u{e9}'\nraise SystemExit(3)\n").code,
        Some(3)
    );
}

#[test]
fn one_stopped_before_its_turn_never_starts() {
    let Some(ending) = ending() else {
        return;
    };
    let who = plugin("pr-early");
    let scratch = tempfile::tempdir().unwrap();
    let mark = scratch.path().join("ran");
    let body = match ending {
        "ps1" => format!("Set-Content -Path '{}' -Value x\n", mark.display()),
        _ => format!("echo x > '{}'\n", mark.display()),
    };

    let ran = go(
        &who,
        &format!("t.{ending}"),
        &body,
        60,
        scratch.path(),
        &|| true,
    );

    assert_eq!(ran, Err(Refused::Cancelled));
    assert!(!mark.exists());
    assert_eq!(left_in(scratch.path()), 0);
}

// Starts a child that writes `begun` at once and `mark` some seconds later, unless it was ended before.
fn starting_one(begun: &Path, mark: &Path, seconds: u64) -> (String, String) {
    let (begun, mark) = (begun.display(), mark.display());
    let posix =
        format!("(echo x > '{begun}'; sleep {seconds}; echo x > '{mark}') >/dev/null 2>&1 &\n");
    // Only on Windows is it called `powershell` and does it take a window style.
    let windows = format!(
        "$inner = \"Set-Content -Path '{begun}' -Value x; Start-Sleep {seconds}; Set-Content -Path '{mark}' -Value x\"
$way = @{{}}
if (-not ($IsMacOS -or $IsLinux)) {{ $way.WindowStyle = 'Hidden' }}
Start-Process (Get-Process -Id $PID).Path @way -ArgumentList '-NoProfile', '-Command', $inner\n"
    );
    (posix, windows)
}

// What a script leaves running goes with it, whether it ended by itself or was stopped.
#[test]
fn what_a_script_started_ends_with_it() {
    let who = plugin("pr-tree");
    let scratch = tempfile::tempdir().unwrap();
    let begun = scratch.path().with_extension("begun");
    let mark = scratch.path().with_extension("alive");
    let (posix, windows) = starting_one(&begun, &mark, 3);
    let at = begun.display();
    let posix = format!("{posix}while [ ! -e '{at}' ]; do sleep 0.1; done\nexit 0\n");
    let windows = format!(
        "{windows}while (-not (Test-Path -LiteralPath '{at}')) {{ Start-Sleep -Milliseconds 50 }}\nexit 0\n"
    );
    for (name, body) in shells(&posix, &windows) {
        let ran = quick(&who, name, body, scratch.path()).unwrap();
        assert_eq!(ran.code, Some(0), "{name}: {}", ran.error.text);
        assert_eq!(left_in(scratch.path()), 0, "{name}");
        std::thread::sleep(Duration::from_secs(6));
        assert!(!mark.exists(), "{name}: what it started outlived it");
        std::fs::remove_file(&begun).unwrap();
    }
}

fn told_of(
    who: &Installed,
    (name, body, seconds): (&str, &str, u64),
    scratch: &Path,
    runs: &Runs,
    stopped: &dyn Fn() -> bool,
) -> (Result<Ran, Refused>, Vec<Vec<Going>>) {
    let args = json!({"name": name, "script": body, "timeoutMs": seconds * 1_000});
    let ticket = look(who, asked(&args).unwrap()).unwrap().ticket;
    let lists = Mutex::new(Vec::new());
    let tell = |going: Vec<Going>| lists.lock().unwrap().push(going);
    let shown = Shown { runs, tell: &tell };
    let ran = super::run(who, &ticket, scratch, shown, stopped);
    (ran, lists.into_inner().unwrap())
}

#[test]
fn a_run_is_told_as_it_starts_and_again_as_it_ends_however_it_does() {
    for (name, body) in shells("exit 3", "exit 3") {
        let who = plugin(&format!("p-told-{name}"));
        let scratch = tempfile::tempdir().unwrap();
        let runs = Runs::default();

        let (ran, lists) = told_of(&who, (name, body, 60), scratch.path(), &runs, &|| false);

        assert_eq!(ran.unwrap().code, Some(3), "{name}");
        assert_eq!(lists.len(), 2, "{name}");
        assert_eq!(lists[0].len(), 1);
        assert_eq!(
            (&*lists[0][0].plugin, &*lists[0][0].script),
            (&*who.id, name)
        );
        assert!(lists[1].is_empty());
        assert!(runs.now().is_empty());
    }
}

#[test]
fn a_run_past_its_time_or_whose_plugin_went_away_is_told_no_more() {
    for (name, body) in shells("sleep 30", "Start-Sleep -Seconds 30") {
        let who = plugin(&format!("p-told-cut-{name}"));
        let scratch = tempfile::tempdir().unwrap();
        let runs = Runs::default();
        let cut = |seconds, stopped: &dyn Fn() -> bool| {
            let script = (name, body, seconds);
            told_of(&who, script, scratch.path(), &runs, stopped)
        };

        let (late, lists) = cut(1, &|| false);
        assert!(late.unwrap().timed_out, "{name}");
        assert_eq!(lists.last(), Some(&Vec::new()), "{name}");

        let began = Instant::now();
        let gone = || began.elapsed() > Duration::from_millis(500);
        let (gone, lists) = cut(600, &gone);
        assert_eq!(gone, Err(Refused::Cancelled), "{name}");
        assert_eq!(lists.len(), 2, "{name}");
        assert_eq!(lists.last(), Some(&Vec::new()), "{name}");
    }
}

#[test]
fn one_that_never_starts_is_never_told() {
    let Some(ending) = ending() else {
        return;
    };
    let who = plugin("p-told-never");
    let scratch = tempfile::tempdir().unwrap();
    let runs = Runs::default();
    let script = (&*format!("t.{ending}"), "exit 0\n", 60);

    let (ran, lists) = told_of(&who, script, scratch.path(), &runs, &|| true);

    assert_eq!(ran, Err(Refused::Cancelled));
    assert!(lists.is_empty());
}

#[test]
fn the_person_stopping_a_run_ends_it_with_what_it_started() {
    let who = plugin("p-told-stop");
    let scratch = tempfile::tempdir().unwrap();
    let begun = scratch.path().with_extension("begun");
    let mark = scratch.path().with_extension("alive");
    let (posix, windows) = starting_one(&begun, &mark, 5);
    let posix = format!("{posix}sleep 30\n");
    let windows = format!("{windows}Start-Sleep 30\n");
    for (name, body) in shells(&posix, &windows) {
        let _ = std::fs::remove_file(&begun);
        let runs = Runs::default();
        let began = Instant::now();
        let ran = std::thread::scope(|scope| {
            scope.spawn(|| {
                while !begun.exists() && began.elapsed() < Duration::from_secs(20) {
                    std::thread::sleep(Duration::from_millis(20));
                }
                for one in runs.now() {
                    runs.stop(&one.run);
                }
            });
            let script = (name, body, 600);
            told_of(&who, script, scratch.path(), &runs, &|| false).0
        });

        let ran = ran.unwrap();
        assert_eq!((ran.code, ran.timed_out), (None, false), "{name}");
        assert!(began.elapsed() < Duration::from_secs(28), "{name}");
        assert!(begun.exists(), "{name}: what it started never began");
        assert!(runs.now().is_empty(), "{name}");
        std::thread::sleep(Duration::from_secs(7));
        assert!(!mark.exists(), "{name}: what it started outlived it");
        std::fs::remove_file(&begun).unwrap();
    }
}

#[test]
fn only_python_named_another_encoding_reads_as_other_words() {
    let read = |script: &str| read_as_other_words("a.py", script);
    for bad in [
        "# coding: utf-7\n",
        "#!/usr/bin/env python3\n# -*- coding: latin-1 -*-\n",
        "# vim: set fileencoding=cp1252 :\n",
        "# recoding coding=utf-7\n",
        "# coding: utf-8-sig\n",
        "# coding:\u{a0}utf-8 coding=utf-7\n",
        "# coding:\u{3000}utf-8 coding: cp1252\n",
        "# coding: , coding=cp1252\n",
    ] {
        assert!(read(bad), "{bad}");
    }
    for good in [
        "# -*- coding: utf-8 -*-\nprint()\n",
        "# coding=UTF_8\n",
        "# about coding in general\n",
        "# coding:\tutf-8 coding=utf-7\n",
        "# coding: \n",
        "import os\nx = 1\n# coding: utf-7\n",
    ] {
        assert!(!read(good), "{good}");
    }
    assert!(!read_as_other_words("a.sh", "# coding: utf-7\n"));
}

fn lacking(permission: &'static str, ask: tisty_plugin::calls::Ask) -> Refused {
    Refused::Lacks(tisty_plugin::calls::Lacks {
        by: tisty_plugin::calls::By::Person,
        permission,
        ask,
    })
}
