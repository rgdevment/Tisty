use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use super::run::stopped;

const ANSWERS_WITHIN: Duration = Duration::from_secs(60);

pub fn in_time(git: &mut Command) -> Output {
    within(ANSWERS_WITHIN, git)
}

fn within(limit: Duration, git: &mut Command) -> Output {
    let mut child = git
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let out = heard(child.stdout.take().unwrap());
    let err = heard(child.stderr.take().unwrap());
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() >= limit {
            stopped(&mut child);
            panic!("did not come back in {limit:?}: {git:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let whole = |said: Receiver<Vec<u8>>| {
        said.recv_timeout(limit.saturating_sub(started.elapsed()))
            .unwrap_or_else(|_| panic!("ended, and what it started kept its output: {git:?}"))
    };
    Output {
        status,
        stdout: whole(out),
        stderr: whole(err),
    }
}

fn heard(mut from: impl Read + Send + 'static) -> Receiver<Vec<u8>> {
    let (tell, said) = channel();
    std::thread::spawn(move || {
        let mut all = Vec::new();
        let _ = from.read_to_end(&mut all);
        let _ = tell.send(all);
    });
    said
}

#[test]
fn one_that_answers_is_heard_whole() {
    let said = in_time(Command::new("git").arg("--version"));
    assert!(said.status.success());
    assert!(String::from_utf8_lossy(&said.stdout).starts_with("git version"));
}

#[test]
#[should_panic(expected = "did not come back")]
fn one_that_does_not_come_back_is_named() {
    let slow = ["-c", "alias.slow=!sleep 3", "slow"];
    within(
        Duration::from_millis(200),
        Command::new("git")
            .args(slow)
            .current_dir(std::env::temp_dir()),
    );
}
