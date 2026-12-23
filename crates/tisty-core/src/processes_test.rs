use super::*;

fn shell(bash_script: &str, powershell_script: &str) -> Option<Command> {
    if let Some(bash) = crate::platform::bash() {
        let mut command = Command::new(bash);
        command.arg("-c").arg(bash_script);
        return Some(command);
    }
    let powershell = crate::platform::powershell()?;
    let mut command = Command::new(powershell);
    command.args(crate::platform::POWERSHELL_ARGS);
    command.arg("-Command").arg(powershell_script);
    Some(command)
}

fn started(command: Command, heard: &[u8], timeout: Duration) -> Started {
    Started {
        command,
        heard: heard.to_vec(),
        timeout,
        asked_at: Instant::now(),
    }
}

#[test]
fn an_exit_code_and_trimmed_stderr_come_back() {
    let Some(command) = shell(
        "printf '  oops  \\n' >&2; exit 3",
        "[Console]::Error.Write('  oops  '); exit 3",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.code, Some(3));
    assert_eq!(ran.said, "oops");
    assert!(!ran.timed_out);
}

#[test]
fn stdin_reaches_the_command() {
    let Some(command) = shell(
        "cat >&2",
        "[Console]::Error.Write([Console]::In.ReadToEnd())",
    ) else {
        return;
    };
    let ran = run(started(command, b"heard this", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.said, "heard this");
    assert_eq!(ran.code, Some(0));
}

#[test]
fn stderr_is_capped_at_the_most_it_keeps() {
    let Some(command) = shell(
        "head -c 200000 /dev/zero | tr '\\0' 'a' >&2",
        "[Console]::Error.Write('a' * 200000)",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.said.len(), SAID_AT_MOST);
    assert!(ran.said_more);
    assert!(ran.said.bytes().all(|one| one == b'a'));
}

#[test]
fn stderr_that_fits_to_the_last_byte_is_not_told_as_cut() {
    let Some(command) = shell(
        "head -c 65536 /dev/zero | tr '\\0' 'a' >&2",
        "[Console]::Error.Write('a' * 65536)",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.said.len(), SAID_AT_MOST);
    assert!(!ran.said_more);
}

#[test]
fn a_command_past_its_timeout_is_cut() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let timeout = Duration::from_millis(400);
    let ran = run(started(command, b"", timeout)).unwrap();
    assert!(ran.timed_out);
    assert_eq!(ran.code, None);
    assert!(ran.took >= timeout);
    assert!(ran.took < Duration::from_secs(10));
}

#[test]
fn the_deadline_counts_from_when_it_was_asked() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let ran = run(Started {
        command,
        heard: Vec::new(),
        timeout: Duration::from_secs(5),
        asked_at: Instant::now() - Duration::from_secs(60),
    })
    .unwrap();
    assert!(ran.timed_out);
    assert_eq!(ran.code, None);
    assert!(ran.took < Duration::from_secs(4));
}

#[test]
fn a_missing_program_is_an_error() {
    let command = Command::new("tisty-no-such-program-anywhere");
    assert!(matches!(
        run(started(command, b"", Duration::from_secs(5))),
        Err(NotRan::Unstarted(why)) if why.kind() == std::io::ErrorKind::NotFound
    ));
}

impl Tie for () {
    fn loosed(self: Box<Self>) {}
}

#[test]
fn a_stop_ends_a_long_child_soon_with_no_timeout_and_no_code() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let before = Instant::now();
    let stopped = || before.elapsed() > Duration::from_millis(400);

    let held = Held {
        stopped: &stopped,
        tied: &|_| Ok(Box::new(())),
        lets_go: false,
    };
    let ran = run_held(started(command, b"", Duration::from_secs(60)), held).unwrap();

    assert!(!ran.timed_out);
    assert_eq!(ran.code, None);
    assert!(before.elapsed() < Duration::from_secs(10));
}

#[test]
fn run_does_not_stop_a_child_that_ends_on_its_own() {
    let Some(command) = shell("exit 4", "exit 4") else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(30))).unwrap();
    assert_eq!(ran.code, Some(4));
    assert!(!ran.timed_out);
}

#[test]
fn a_child_that_cannot_be_tied_does_not_run() {
    let Some(command) = shell("sleep 30", "Start-Sleep -Seconds 30") else {
        return;
    };
    let before = Instant::now();
    let held = Held {
        stopped: &|| false,
        tied: &|_| Err(std::io::Error::other("untied")),
        lets_go: false,
    };

    assert!(matches!(
        run_held(started(command, b"", Duration::from_secs(60)), held),
        Err(NotRan::Untied(why)) if why.to_string() == "untied"
    ));
    assert!(before.elapsed() < Duration::from_secs(10));
}

#[test]
fn what_ties_a_child_is_let_go_before_the_answer() {
    struct Let(std::sync::Arc<std::sync::atomic::AtomicBool>);
    impl Tie for Let {
        fn loosed(self: Box<Self>) {}
    }
    impl Drop for Let {
        fn drop(&mut self) {
            self.0.store(true, std::sync::atomic::Ordering::SeqCst);
        }
    }
    let Some(command) = shell("exit 0", "exit 0") else {
        return;
    };
    let gone = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let held = Held {
        stopped: &|| false,
        tied: &|_| Ok(Box::new(Let(std::sync::Arc::clone(&gone)))),
        lets_go: false,
    };

    let ran = run_held(started(command, b"", Duration::from_secs(30)), held).unwrap();

    assert_eq!(ran.code, Some(0));
    assert!(gone.load(std::sync::atomic::Ordering::SeqCst));
}

#[test]
fn only_a_child_that_ends_by_itself_and_may_leave_things_running_is_loosed() {
    struct Told(std::sync::mpsc::Sender<&'static str>);
    impl Tie for Told {
        fn loosed(self: Box<Self>) {
            let _ = self.0.send("loosed");
        }
    }
    impl Drop for Told {
        fn drop(&mut self) {
            let _ = self.0.send("ended");
        }
    }
    let first_told = |lets_go: bool, timeout: Duration| {
        let command = shell("sleep 1", "Start-Sleep -Seconds 1")?;
        let (tell, told) = std::sync::mpsc::channel();
        let held = Held {
            stopped: &|| false,
            tied: &|_| Ok(Box::new(Told(tell.clone()))),
            lets_go,
        };
        run_held(started(command, b"", timeout), held).unwrap();
        told.recv_timeout(Duration::from_secs(5)).ok()
    };
    let Some(loosed) = first_told(true, Duration::from_secs(60)) else {
        return;
    };

    assert_eq!(loosed, "loosed");
    assert_eq!(first_told(false, Duration::from_secs(60)), Some("ended"));
    assert_eq!(first_told(true, Duration::ZERO), Some("ended"));
}

#[test]
fn a_child_that_says_more_than_is_kept_still_ends_on_its_own() {
    let Some(command) = shell(
        "i=0; while [ $i -lt 3000 ]; do echo 0123456789012345678901234567890123456789 >&2; i=$((i+1)); done; exit 5",
        "$line = 'x' * 200000; [Console]::Error.Write($line); [Console]::Error.Write($line); exit 5",
    ) else {
        return;
    };
    let ran = run(started(command, b"", Duration::from_secs(60))).unwrap();

    assert_eq!(ran.code, Some(5));
    assert_eq!(ran.said.len(), SAID_AT_MOST);
    assert!(ran.said_more);
}
