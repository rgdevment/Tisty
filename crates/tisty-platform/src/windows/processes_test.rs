use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use super::{Seen, System, left_among, snapshot};
use crate::{Interpreters, Processes, conformance};

#[test]
fn processes_keep_the_contract() {
    let mut long = Command::new("ping");
    long.args(["-n", "30", "127.0.0.1"]);

    conformance::processes(&System, long);
}

#[test]
fn powershell_runs_past_the_execution_policy() {
    assert_eq!(System::POWERSHELL_ARGS, ["-ExecutionPolicy", "Bypass"]);
}

fn seen(pid: u32, parent: Option<u32>, started: u64) -> Seen {
    Seen {
        pid,
        parent,
        started,
        console_host: false,
    }
}

fn sorted(mut pids: Vec<u32>) -> Vec<u32> {
    pids.sort_unstable();
    pids
}

#[test]
fn descendants_at_every_level_are_found() {
    let all = [
        seen(1, None, 10),
        seen(2, Some(1), 20),
        seen(3, Some(1), 20),
        seen(4, Some(2), 30),
        seen(5, Some(4), 40),
        seen(6, Some(99), 40),
    ];

    assert_eq!(sorted(left_among(1, &all)), [2, 3, 4, 5]);
}

#[test]
fn a_reused_pid_is_skipped_together_with_its_children() {
    let all = [
        seen(1, None, 100),
        seen(2, Some(1), 150),
        seen(3, Some(1), 50),
        seen(4, Some(3), 200),
    ];

    assert_eq!(left_among(1, &all), [2]);
}

#[test]
fn the_console_host_is_dropped_and_its_sibling_kept() {
    let mut host = seen(2, Some(1), 20);
    host.console_host = true;
    let all = [seen(1, None, 10), host, seen(3, Some(1), 20)];

    assert_eq!(left_among(1, &all), [3]);
}

#[test]
fn a_child_whose_start_could_not_be_read_is_kept() {
    let all = [seen(1, None, 100), seen(2, Some(1), 0)];

    assert_eq!(left_among(1, &all), [2]);
}

#[test]
fn an_unknown_root_leaves_nothing() {
    let all = [seen(1, None, 10), seen(2, Some(1), 20)];

    assert!(left_among(7, &all).is_empty());
}

#[test]
fn a_parent_loop_ends_and_never_returns_the_root() {
    let all = [seen(1, Some(2), 10), seen(2, Some(1), 10)];

    assert_eq!(left_among(1, &all), [2]);
}

#[test]
fn a_root_without_children_leaves_nothing() {
    let all = [seen(1, None, 10), seen(2, None, 20)];

    assert!(left_among(1, &all).is_empty());
}

#[test]
fn felling_a_shell_frees_its_pipe_with_its_child_gone() {
    let mut shell = Command::new("cmd.exe");
    shell
        .args(["/c", "ping", "-n", "30", "127.0.0.1"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = shell.spawn().unwrap();
    let mut out = child.stdout.take().unwrap();
    let (done, ended) = mpsc::channel();
    std::thread::spawn(move || {
        let mut sink = Vec::new();
        let _ = out.read_to_end(&mut sink);
        let _ = done.send(());
    });
    std::thread::sleep(Duration::from_millis(1500));
    assert!(!left_among(child.id(), &snapshot()).is_empty());

    System.felled(&mut child);

    assert!(ended.recv_timeout(Duration::from_secs(10)).is_ok());
    assert!(child.try_wait().unwrap().is_some());
}

#[test]
fn the_parent_of_a_test_run_has_a_name() {
    let name = System.parent_name();

    assert!(name.is_some_and(|name| !name.is_empty()));
}

#[test]
fn the_parent_of_a_test_run_has_an_id_other_than_its_own() {
    let parent = System.parent_id();

    assert!(parent.is_some_and(|parent| parent != std::process::id()));
}
