use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use tisty_core::processes::{Held, Ran, Started, run_held};

use crate::platform::{Current, Tether};

const PLAYING: &str = "answers::user_hooks::leaving_tests::playing_a_part";
const PART: &str = "TISTY_LEAVING_PART";
const ROOM: &str = "TISTY_LEAVING_ROOM";
const LONG: Duration = Duration::from_secs(50);

// Cut short, or with Tisty gone, it takes all it started. Ended by itself it leaves it, as it will for the agent.
fn by_the_window() -> Held<'static> {
    Held {
        stopped: &|| false,
        tied: &|child| Current.tethered(child),
        lets_go: true,
    }
}

fn begun(room: &Path) -> PathBuf {
    room.join("begun")
}

fn asked(room: &Path) -> PathBuf {
    room.join("asked")
}

fn alive(room: &Path) -> PathBuf {
    room.join("alive")
}

fn appears(at: &Path, within: Duration) -> bool {
    let began = Instant::now();
    while !at.exists() {
        if began.elapsed() >= within {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    true
}

// This same test program stands for the script and for all it starts: no interpreter to wait for on a slow disk.
fn part(named: &str, room: &Path) -> Command {
    let mut one = Command::new(std::env::current_exe().unwrap());
    one.args(["--exact", PLAYING, "--ignored"])
        .env(PART, named)
        .env(ROOM, room)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    one
}

fn dry_run(script: &str, room: &Path, timeout: Duration, held: Held<'_>) -> Ran {
    let started = Started {
        command: part(script, room),
        heard: Vec::new(),
        timeout,
        asked_at: Instant::now(),
    };
    run_held(started, held).unwrap()
}

#[test]
#[ignore = "a part the other tests start, each in a process of its own"]
fn playing_a_part() {
    let (Ok(named), Some(room)) = (std::env::var(PART), std::env::var_os(ROOM)) else {
        return;
    };
    let room = PathBuf::from(room);
    match named.as_str() {
        "one that ends" | "one that goes on" => {
            // Whoever started the last one is gone by then, so the tree no longer leads to it.
            part("one between", &room).status().unwrap();
            assert!(appears(&begun(&room), LONG));
            if named == "one that goes on" {
                std::thread::sleep(LONG);
            }
        }
        #[expect(
            clippy::zombie_processes,
            reason = "it has to outlive whoever started it"
        )]
        "one between" => {
            part("the one left", &room).spawn().unwrap();
        }
        "the one left" => {
            std::fs::write(begun(&room), "").unwrap();
            if appears(&asked(&room), LONG) {
                std::fs::write(alive(&room), "").unwrap();
            }
        }
        "Tisty" => {
            let trying = room.clone();
            std::thread::spawn(move || {
                dry_run("one that goes on", &trying, LONG, by_the_window());
            });
            assert!(appears(&begun(&room), LONG));
            Current.let_go_of_all();
            std::process::exit(0);
        }
        other => panic!("no part is called {other}"),
    }
}

fn still_there(room: &Path, within: Duration) -> bool {
    assert!(
        begun(room).exists(),
        "what it started never began, so its silence proves nothing"
    );
    std::fs::write(asked(room), "").unwrap();
    appears(&alive(room), within)
}

const SILENCE: Duration = Duration::from_secs(3);

#[test]
fn a_dry_run_out_of_time_takes_all_it_started() {
    let room = tempfile::tempdir().unwrap();
    let within = Duration::from_secs(10);

    let ran = dry_run("one that goes on", room.path(), within, by_the_window());

    assert!(ran.timed_out, "{ran:?}");
    assert!(!still_there(room.path(), SILENCE));
}

#[test]
fn a_dry_run_stopped_takes_all_it_started() {
    let room = tempfile::tempdir().unwrap();
    let held = Held {
        stopped: &|| begun(room.path()).exists(),
        ..by_the_window()
    };

    let ran = dry_run("one that goes on", room.path(), LONG, held);

    assert_eq!((ran.code, ran.timed_out), (None, false), "{ran:?}");
    assert!(!still_there(room.path(), SILENCE));
}

#[test]
fn a_dry_run_ends_with_all_it_started_when_tisty_quits() {
    let room = tempfile::tempdir().unwrap();

    let quit = part("Tisty", room.path()).status().unwrap();

    assert!(quit.success());
    assert!(!still_there(room.path(), SILENCE));
}

#[test]
fn a_dry_run_that_ends_by_itself_leaves_what_it_started() {
    let room = tempfile::tempdir().unwrap();

    let ran = dry_run("one that ends", room.path(), LONG, by_the_window());

    assert_eq!(ran.code, Some(0), "{ran:?}");
    assert!(still_there(room.path(), LONG), "what it left was ended");
}
