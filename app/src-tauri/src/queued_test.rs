use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::{DRAFTS, IN_LINE, Line, drafts_named, in_line_named};

fn until_all(done: &Mutex<Vec<u32>>, count: usize) -> Vec<u32> {
    let began = Instant::now();
    while done.lock().unwrap().len() < count && began.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(2));
    }
    done.lock().unwrap().clone()
}

#[test]
fn two_writes_sent_without_waiting_land_in_the_order_they_were_sent() {
    let done = Arc::new(Mutex::new(Vec::new()));
    let landed = Arc::clone(&done);
    let line = Line::new("tisty-test", move |one: u32| {
        if one == 0 {
            std::thread::sleep(Duration::from_millis(60));
        }
        landed.lock().unwrap().push(one);
    });

    line.hand(0).unwrap();
    line.hand(1).unwrap();

    assert_eq!(until_all(&done, 2), vec![0, 1]);
}

#[test]
fn a_long_run_of_writes_keeps_its_order() {
    let done = Arc::new(Mutex::new(Vec::new()));
    let landed = Arc::clone(&done);
    let line = Line::new("tisty-test", move |one: u32| {
        std::thread::sleep(Duration::from_micros(u64::from(one % 7) * 100));
        landed.lock().unwrap().push(one);
    });

    for one in 0..200 {
        line.hand(one).unwrap();
    }

    assert_eq!(until_all(&done, 200), (0..200).collect::<Vec<_>>());
}

#[test]
fn a_write_that_breaks_leaves_the_line_to_the_next_one() {
    let done = Arc::new(Mutex::new(Vec::new()));
    let landed = Arc::clone(&done);
    let line = Line::new("tisty-test", move |one: u32| {
        let _ = crate::surviving::caught("in_line", || {
            assert_ne!(one, 1, "the second write breaks");
            landed.lock().unwrap().push(one);
        });
    });

    for one in 0..3 {
        line.hand(one).unwrap();
    }

    assert_eq!(until_all(&done, 2), vec![0, 2]);
}

#[test]
fn the_writes_a_tick_makes_go_in_line_and_the_reads_that_never_waited_do_not() {
    for write in [
        "complete",
        "owed",
        "patch",
        "capture",
        "discard",
        "reopen",
        "steps_said",
    ] {
        assert!(in_line_named(write), "{write}");
    }
    for apart in [
        "snapshot",
        "doc_write",
        "docs",
        "keep_shortcut",
        "menu_pasted",
        "keep_locale",
    ] {
        assert!(!in_line_named(apart), "{apart}");
    }
}

#[test]
fn every_command_in_line_is_one_the_window_can_call_and_none_is_named_twice() {
    let handled = include_str!("handlers.rs");
    let lines = [IN_LINE, DRAFTS].concat();
    for one in &lines {
        let handled_here = [",", "\n"]
            .iter()
            .any(|after| handled.contains(&format!("::{one}{after}")));
        assert!(handled_here, "{one} is not handled");
    }
    let mut named = lines.clone();
    named.sort_unstable();
    named.dedup();
    assert_eq!(named.len(), lines.len());
}

// The threads the other commands share may all be waiting for the session, and a draft is what outlives that.
#[test]
fn every_command_of_a_draft_goes_in_a_line_of_its_own_and_runs_there() {
    let drafting = include_str!("answers/drafting.rs");
    let commands: Vec<_> = drafting
        .split("#[tauri::command")
        .skip(1)
        .map(|one| {
            let (_, named) = one.split_once("pub fn ").unwrap();
            (one, named.split_once('(').unwrap().0)
        })
        .collect();

    assert_eq!(commands.len(), DRAFTS.len());
    for (written, named) in commands {
        assert!(drafts_named(named) && !in_line_named(named), "{named}");
        assert!(
            written.starts_with(']'),
            "{named} would leave its line for a shared thread"
        );
    }
}
