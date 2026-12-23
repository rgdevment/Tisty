use super::*;

#[test]
fn only_known_extensions_have_an_interpreter() {
    assert_eq!(
        interpreter("exe").map(|_| ()),
        Err(NotRun::NoInterpreter("none"))
    );
}

#[test]
fn a_ran_script_blocks_only_on_two_within_its_time() {
    let ran = |code, timed_out| Ran {
        code: Some(code),
        said: String::new(),
        said_more: false,
        timed_out,
        took: Duration::ZERO,
    };
    assert!(ran(2, false).blocks());
    assert!(!ran(2, true).blocks());
    assert!(!ran(1, false).blocks());
}

fn run_named(name: &str, script: &str, heard: &[u8], timeout: Duration) -> Ran {
    let scratch = tempfile::tempdir().unwrap();
    let ran = run(Asked {
        name,
        script: script.as_bytes(),
        scratch: scratch.path(),
        heard: heard.to_vec(),
        event: "before-tool",
        agent: "codex",
        timeout,
        linux: None,
    })
    .unwrap();
    assert_eq!(std::fs::read_dir(scratch.path()).unwrap().count(), 0);
    ran
}

// PowerShell on Windows, and a POSIX shell wherever one is found, so Windows runs the Linux scripts too.
fn shells<'a>(windows: &'a str, posix: &'a str) -> Vec<(&'static str, &'a str)> {
    let mut scripts = Vec::new();
    if cfg!(windows) {
        scripts.push(("t.ps1", windows));
    }
    if interpreter("sh").is_ok() {
        scripts.push(("t.sh", posix));
    }
    assert!(!scripts.is_empty());
    scripts
}

fn each_shell(
    windows: &str,
    posix: &str,
    heard: &[u8],
    timeout: Duration,
) -> Vec<(&'static str, Ran)> {
    shells(windows, posix)
        .into_iter()
        .map(|(name, script)| (name, run_named(name, script, heard, timeout)))
        .collect()
}

const LONG: Duration = Duration::from_secs(60);

#[test]
fn a_script_that_exits_two_with_a_message_blocks_and_says_why() {
    for (name, ran) in each_shell(
        "[Console]::Error.WriteLine('no rm here'); exit 2",
        "echo 'no rm here' >&2; exit 2",
        b"{}",
        LONG,
    ) {
        assert_eq!(ran.code, Some(2), "{name}");
        assert_eq!(ran.said, "no rm here", "{name}");
        assert!(ran.blocks(), "{name}");
    }
}

#[test]
fn a_script_that_exits_zero_or_one_does_not_block() {
    for code in [0, 1] {
        let said = format!("exit {code}");
        for (name, ran) in each_shell(&said, &said, b"{}", LONG) {
            assert_eq!((ran.code, ran.blocks()), (Some(code), false), "{name}");
        }
    }
}

#[test]
fn a_script_hears_what_the_agent_said_and_which_event_and_agent_asked() {
    for (name, ran) in each_shell(
        "$said = [Console]::In.ReadToEnd().Trim(); [Console]::Error.WriteLine(\"$said|$env:TISTY_HOOK_EVENT|$env:TISTY_HOOK_AGENT\")",
        "read -r said; echo \"$said|$TISTY_HOOK_EVENT|$TISTY_HOOK_AGENT\" >&2",
        b"{\"a\":1}\n",
        LONG,
    ) {
        assert_eq!(ran.said, "{\"a\":1}|before-tool|codex", "{name}");
    }
}

#[test]
fn a_script_that_outlasts_its_time_is_felled_and_never_blocks() {
    for (name, ran) in each_shell(
        "Start-Sleep -Seconds 10; exit 2",
        "sleep 10; exit 2",
        b"{}",
        Duration::from_millis(500),
    ) {
        assert!(ran.timed_out, "{name}");
        assert!(!ran.blocks(), "{name}");
        assert!(ran.took < Duration::from_secs(6), "{name} {:?}", ran.took);
    }
}

#[cfg(unix)]
#[test]
fn a_script_that_outlasts_its_time_takes_what_it_started_with_it() {
    let scratch = tempfile::tempdir().unwrap();
    let left = scratch.path().join("left");
    let script = format!("sleep 30 &\necho $! > '{}'\nwait\n", left.display());
    let ran = run_named("t.sh", &script, b"{}", Duration::from_millis(500));
    assert!(ran.timed_out);
    let pid = std::fs::read_to_string(&left).unwrap();
    assert!(
        gone_within(pid.trim(), Duration::from_secs(5)),
        "sleep {} outlived its script",
        pid.trim()
    );
}

// A KILL lands only once the process runs again, and its orphan stays a zombie until reaped.
#[cfg(unix)]
fn gone_within(pid: &str, time: Duration) -> bool {
    let began = Instant::now();
    while running(pid) {
        if began.elapsed() >= time {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

#[cfg(unix)]
fn running(pid: &str) -> bool {
    let shown = std::process::Command::new("ps")
        .args(["-o", "stat=", "-p", pid])
        .output()
        .unwrap();
    let state = String::from_utf8_lossy(&shown.stdout);
    let state = state.trim();
    !state.is_empty() && !state.starts_with('Z')
}

#[test]
fn what_a_script_says_on_stderr_is_cut_at_the_cap() {
    for (name, ran) in each_shell(
        "$text = 'a' * 70000; [Console]::Error.Write($text)",
        "head -c 70000 /dev/zero | tr '\\000' a >&2",
        b"{}",
        LONG,
    ) {
        assert_eq!(ran.said.len(), SAID_AT_MOST, "{name}");
        assert!(ran.said.bytes().all(|one| one == b'a'), "{name}");
    }
}

#[test]
fn a_script_that_does_not_read_a_big_input_still_ends() {
    let heard = vec![b'x'; 512 * 1024];
    for (name, ran) in each_shell("exit 0", "exit 0", &heard, LONG) {
        assert_eq!(ran.code, Some(0), "{name}");
    }
}

#[test]
fn a_name_with_no_known_extension_is_not_run() {
    let scratch = tempfile::tempdir().unwrap();
    let asked = Asked {
        name: "t.exe",
        script: b"",
        scratch: scratch.path(),
        heard: Vec::new(),
        event: "stop",
        agent: "codex",
        timeout: LONG,
        linux: None,
    };
    assert_eq!(run(asked), Err(NotRun::NoInterpreter("none")));
}

#[test]
fn a_script_that_started_and_cannot_be_tied_is_told_as_untied() {
    for (name, script) in shells("Start-Sleep -Seconds 30", "sleep 30") {
        let scratch = tempfile::tempdir().unwrap();
        let mut asked = linux_asked(name, None, scratch.path());
        asked.script = script.as_bytes();
        let held = Held {
            stopped: &|| false,
            tied: &|_| Err(std::io::Error::other("untied")),
            lets_go: false,
        };
        assert_eq!(
            run_held(asked, held),
            Err(NotRun::Untied("untied".to_string())),
            "{name}"
        );
    }
}

#[test]
fn a_script_whose_copy_cannot_be_written_is_told_as_an_io_failure() {
    for (name, script) in shells("exit 0", "exit 0") {
        let folder = tempfile::tempdir().unwrap();
        let scratch = folder.path().join("taken");
        std::fs::write(&scratch, b"").unwrap();
        let mut asked = linux_asked(name, None, &scratch);
        asked.script = script.as_bytes();
        let ran = run(asked);
        assert!(matches!(ran, Err(NotRun::Io(_))), "{name} {ran:?}");
    }
}

#[test]
fn on_path_finds_a_program_only_in_an_absolute_directory() {
    assert!(on_path("definitely-not-a-program-tisty").is_none());
    let shell = interpreter(if cfg!(windows) { "ps1" } else { "sh" }).unwrap();
    assert!(shell.0.is_absolute());
}

#[test]
fn a_script_leaving_a_background_process_holding_stderr_neither_hangs_nor_loses_what_it_said() {
    for (name, warm) in shells(
        "Start-Process -NoNewWindow -FilePath powershell.exe -ArgumentList '-NoProfile','-Command','exit 0'; exit 0",
        "exit 0",
    ) {
        assert_eq!(
            run_named(name, warm, b"{}", LONG).code,
            Some(0),
            "warming {name}"
        );
    }
    for (name, ran) in each_shell(
        "Start-Process -NoNewWindow -FilePath powershell.exe -ArgumentList '-NoProfile','-Command','Start-Sleep -Seconds 8'; [Console]::Error.WriteLine('early'); exit 0",
        "sleep 8 &\necho early >&2\nexit 0",
        b"{}",
        LONG,
    ) {
        assert_eq!(ran.code, Some(0), "{name}");
        assert_eq!(ran.said, "early", "{name}");
        assert!(ran.took < Duration::from_secs(6), "{name} {:?}", ran.took);
    }
}

#[cfg(windows)]
#[test]
fn a_shell_script_runs_with_gits_own_bash_and_never_with_wsls() {
    let installed = std::env::var_os("ProgramFiles")
        .map(|at| {
            std::path::PathBuf::from(at)
                .join("Git")
                .join("bin")
                .join("bash.exe")
        })
        .is_some_and(|at| at.is_file());
    if let Ok((bash, _)) = interpreter("sh") {
        let said = bash.to_string_lossy().to_lowercase();
        assert!(
            said.ends_with("bash.exe")
                && !said.contains("system32")
                && !said.contains("windowsapps"),
            "{said}"
        );
    } else {
        assert!(!installed);
    }
}

fn linux_asked<'a>(name: &'a str, linux: Option<Linux<'a>>, scratch: &'a Path) -> Asked<'a> {
    Asked {
        name,
        script: b"exit 0\n",
        scratch,
        heard: Vec::new(),
        event: "before-tool",
        agent: "codex",
        timeout: Duration::from_secs(30),
        linux,
    }
}

#[cfg(windows)]
fn args_of(command: &Command) -> Vec<String> {
    command
        .get_args()
        .map(|one| one.to_string_lossy().into_owned())
        .collect()
}

#[cfg(windows)]
#[test]
fn a_linux_command_runs_the_interpreter_in_the_distro_under_a_timeout_with_the_event_and_agent() {
    let linux = Linux {
        distro: "Ubuntu-26.04",
        folder: "/home/mario/.cache/tisty/hooks/",
    };
    let scratch = Path::new("scratch");
    let asked = linux_asked("guard.sh", Some(linux), scratch);
    let command =
        linux_command("sh", asked.linux.as_ref().unwrap(), "01-guard.sh", &asked).unwrap();
    assert!(
        command
            .get_program()
            .to_string_lossy()
            .to_lowercase()
            .ends_with("wsl.exe")
    );
    let args = args_of(&command);
    assert_eq!(
        args[..9],
        [
            "-d",
            "Ubuntu-26.04",
            "--exec",
            "/usr/bin/env",
            "TISTY_HOOK_EVENT=before-tool",
            "TISTY_HOOK_AGENT=codex",
            "/bin/sh",
            "-c",
            IN_LINUX,
        ]
    );
    assert_eq!(
        args[9..],
        [
            "sh",
            "bash",
            "30",
            "bash",
            "/home/mario/.cache/tisty/hooks/01-guard.sh"
        ]
    );
}

#[cfg(windows)]
#[test]
fn each_extension_has_its_linux_interpreter_and_powershell_runs_as_a_file() {
    let linux = Linux {
        distro: "d",
        folder: "/h",
    };
    let scratch = Path::new("scratch");
    let tail = |ext: &str| {
        let asked = linux_asked("x", Some(linux_of(&linux)), scratch);
        let command = linux_command(ext, asked.linux.as_ref().unwrap(), "f", &asked).unwrap();
        args_of(&command)[10..].to_vec()
    };
    assert_eq!(tail("py"), ["python3", "30", "python3", "/h/f"]);
    assert_eq!(tail("js"), ["node", "30", "node", "/h/f"]);
    assert_eq!(
        tail("ps1"),
        [
            "pwsh",
            "30",
            "pwsh",
            "-NoProfile",
            "-NonInteractive",
            "-File",
            "/h/f"
        ]
    );
}

#[cfg(windows)]
fn linux_of<'a>(linux: &Linux<'a>) -> Linux<'a> {
    Linux {
        distro: linux.distro,
        folder: linux.folder,
    }
}

#[cfg(windows)]
#[test]
fn a_linux_timeout_is_at_least_one_second_and_rounded_up_so_the_cut_here_comes_first() {
    let linux = Linux {
        distro: "d",
        folder: "/h",
    };
    let scratch = Path::new("scratch");
    let mut asked = linux_asked("x.sh", Some(linux_of(&linux)), scratch);
    asked.timeout = Duration::from_millis(200);
    let command = linux_command("sh", asked.linux.as_ref().unwrap(), "f", &asked).unwrap();
    assert_eq!(args_of(&command)[11], "1");
    asked.timeout = Duration::from_millis(19_400);
    let command = linux_command("sh", asked.linux.as_ref().unwrap(), "f", &asked).unwrap();
    assert_eq!(args_of(&command)[11], "20");
}

#[test]
fn an_unknown_extension_has_no_linux_interpreter() {
    assert_eq!(linux_interpreter("exe"), None);
    assert_eq!(linux_interpreter("sh").map(|one| one.0), Some("bash"));
}

fn left_after(code: Option<i32>, said: &str, took: Duration) -> Ran {
    Ran {
        code,
        said: said.into(),
        said_more: false,
        timed_out: false,
        took,
    }
}

fn left(code: Option<i32>, said: &str) -> Ran {
    left_after(code, said, Duration::ZERO)
}

#[test]
fn a_127_with_the_marker_means_nothing_in_the_distro_runs_that_extension() {
    let none = "tisty: nothing in this distro runs pwsh";
    assert_eq!(
        in_linux(left(Some(127), none), "ps1", LONG),
        Err(NotRun::NoInterpreter("ps1"))
    );
    let other = in_linux(left(Some(127), "my own: not found"), "sh", LONG).unwrap();
    assert_eq!(other.code, Some(127));
    assert!(!other.timed_out);
    let marker_with_other_code = in_linux(left(Some(1), none), "sh", LONG).unwrap();
    assert_eq!(marker_with_other_code.code, Some(1));
}

#[test]
fn a_124_in_the_distro_is_a_timeout_and_never_a_block() {
    let ran = in_linux(left_after(Some(124), "", LONG), "sh", LONG).unwrap();
    assert!(ran.timed_out);
    assert!(!ran.blocks());
    let two = in_linux(left(Some(2), "no"), "sh", LONG).unwrap();
    assert!(!two.timed_out);
    assert!(two.blocks());
}

#[cfg(not(windows))]
#[test]
fn off_windows_a_linux_run_reports_no_interpreter() {
    let scratch = tempfile::tempdir().unwrap();
    let linux = Linux {
        distro: "d",
        folder: "/h",
    };
    let asked = linux_asked("x.sh", Some(linux), scratch.path());
    assert_eq!(run(asked), Err(NotRun::NoInterpreter("sh")));
}

#[test]
fn a_124_the_script_exited_with_on_its_own_is_not_a_timeout() {
    let quick = in_linux(
        left_after(Some(124), "", Duration::from_secs(1)),
        "sh",
        LONG,
    )
    .unwrap();
    assert!(!quick.timed_out);
    assert_eq!(quick.code, Some(124));
}

#[test]
fn a_124_after_the_whole_time_is_a_timeout_and_the_exact_time_counts() {
    let limit = Duration::from_secs(5);
    for took in [limit, limit + Duration::from_secs(2)] {
        let ran = in_linux(left_after(Some(124), "", took), "sh", limit).unwrap();
        assert!(ran.timed_out, "{took:?}");
    }
    let early = in_linux(
        left_after(Some(124), "", limit - Duration::from_millis(1)),
        "sh",
        limit,
    )
    .unwrap();
    assert!(!early.timed_out);
}

#[test]
fn a_hook_is_told_apart_by_eight_lowercase_hex_that_do_not_move() {
    let print = print_of("CANARIO-hook.sh");

    assert_eq!(print.len(), 8);
    assert!(
        print
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
        "{print}"
    );
    assert_eq!(print, print_of("CANARIO-hook.sh"));
    assert_ne!(print, print_of("another.sh"));
    assert!(!print.contains("CANARIO"));
}

#[test]
fn what_a_failure_said_loses_the_hook_name() {
    assert_eq!(
        unnamed("cannot run CANARIO-hook.sh here", "CANARIO-hook.sh"),
        "cannot run <hook> here"
    );
    assert_eq!(unnamed("nothing to hide", ""), "nothing to hide");
}

#[test]
fn powershell_reads_the_very_text_it_was_given() {
    let mark = "\u{feff}".as_bytes();
    assert!(marked("ps1", "'é'".as_bytes()).starts_with(mark));
    assert_eq!(marked("ps1", b"exit 0"), b"exit 0");
    assert_eq!(marked("sh", "echo é".as_bytes()), "echo é".as_bytes());
    let already = "\u{feff}'é'".as_bytes();
    assert_eq!(marked("ps1", already), already);
    if interpreter("ps1").is_err() {
        return;
    }
    let script = "$a = '\u{2013}\u{e9}'; exit $a.Length";
    let ran = run_named("guard.ps1", script, b"", Duration::from_secs(60));
    assert_eq!(ran.code, Some(2));
}
